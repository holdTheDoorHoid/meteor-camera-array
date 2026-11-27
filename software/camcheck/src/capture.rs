//! Connecting to one camera and recording when each frame arrives.
//!
//! Uses the pure-Rust `retina` RTSP client. Frames are reassembled from network packets
//! but never decoded into pictures, so no video library is needed.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use futures::StreamExt;
use retina::client::{
    Credentials, PlayOptions, SessionOptions, SetupOptions, TcpTransportOptions, Transport,
    UdpTransportOptions,
};
use retina::codec::{CodecItem, ParametersRef, VideoParametersCodec};
use serde::Serialize;
use tokio::sync::watch;

use crate::analysis::FrameRecord;
use crate::config::Camera;
use crate::redact::Redactor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TransportChoice {
    Tcp,
    Udp,
}

#[derive(Debug, Clone)]
pub struct CaptureOptions {
    /// How long to measure, after the warm-up.
    pub duration: Duration,
    /// Frames arriving in this time after the stream starts are not counted.
    pub warmup: Duration,
    pub transport: TransportChoice,
    pub connect_timeout: Duration,
    /// Give up if no frame arrives for this long.
    pub stall_timeout: Duration,
    /// Stop as soon as the first frame has arrived (used by `probe`).
    pub first_frame_only: bool,
    /// User name and password for cameras whose address has none.
    pub default_username: Option<String>,
    pub default_password: Option<String>,
}

/// What the stream says about itself.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StreamInfo {
    /// "H.264", "H.265", or the name the camera gave if it is something else.
    pub codec: String,
    /// Codec details as a standard code, for example avc1.640033 (profile and level).
    pub codec_detail: Option<String>,
    /// Picture size declared inside the video stream itself (the sequence parameter set).
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// Frame rate written into the video stream (sequence parameter set), if the camera
    /// writes one. Often a maximum rather than the real rate.
    pub declared_fps_in_stream: Option<f64>,
    /// Frame rate the camera announces in its RTSP description (SDP `a=framerate`), if any.
    pub declared_fps_in_description: Option<f64>,
    /// Camera software name from the RTSP description (SDP `a=tool`), if any.
    pub server_tool: Option<String>,
    /// Other streams the camera offers (audio, metadata) which were not used.
    pub other_streams: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EndReason {
    /// Ran for the full time asked for.
    Completed,
    /// Stopped early with Ctrl-C.
    StoppedByUser,
    /// The camera closed the stream.
    StreamEnded,
    /// No frame arrived for longer than the stall limit.
    Stalled,
    /// Could not connect, or an error stopped the stream.
    Error,
}

#[derive(Debug, Clone)]
pub struct CaptureResult {
    pub info: Option<StreamInfo>,
    pub frames: Vec<FrameRecord>,
    pub end: EndReason,
    /// Plain-language explanation of how the run ended (passwords removed).
    pub end_message: String,
    /// How many times the camera changed its stream settings mid-run.
    pub parameter_changes: u32,
    /// Seconds of measuring actually done (after the warm-up).
    pub measured_for_s: f64,
}

fn codec_name(encoding: &str) -> String {
    match encoding.to_ascii_lowercase().as_str() {
        "h264" => "H.264".into(),
        "h265" => "H.265".into(),
        other => other.to_ascii_uppercase(),
    }
}

fn fill_params(info: &mut StreamInfo, p: Option<ParametersRef<'_>>) {
    if let Some(ParametersRef::Video(v)) = p {
        let (w, h) = v.pixel_dimensions();
        info.width = Some(w);
        info.height = Some(h);
        info.codec_detail = Some(v.rfc6381_codec().to_string());
        info.declared_fps_in_stream = v
            .frame_rate()
            .filter(|(num, den)| *num > 0 && *den > 0)
            .map(|(num, den)| den as f64 / num as f64);
        info.codec = match v.codec_params() {
            VideoParametersCodec::H264 { .. } => "H.264".into(),
            VideoParametersCodec::H265 { .. } => "H.265".into(),
            _ => info.codec.clone(),
        };
    }
}

/// A live count of frames, for progress lines while a run is going.
pub type FrameCounter = Arc<AtomicU64>;

/// Connect to one camera and record frames until the time is up, the stream stops, or
/// `stop` turns true. Never panics on camera misbehaviour; problems end up in the result.
pub async fn capture(
    cam: &Camera,
    opts: &CaptureOptions,
    t0: Instant,
    mut stop: watch::Receiver<bool>,
    counter: FrameCounter,
    redactor: &Redactor,
    log: impl Fn(&str),
) -> CaptureResult {
    let mut result = CaptureResult {
        info: None,
        frames: Vec::new(),
        end: EndReason::Error,
        end_message: String::new(),
        parameter_changes: 0,
        measured_for_s: 0.0,
    };
    let fail = |mut r: CaptureResult, msg: String| {
        r.end = EndReason::Error;
        r.end_message = redactor.clean(&msg);
        r
    };

    let username = cam
        .address
        .username
        .clone()
        .or(opts.default_username.clone());
    let password = cam
        .address
        .password
        .clone()
        .or(opts.default_password.clone());
    let creds = username.map(|username| Credentials {
        username,
        password: password.unwrap_or_default(),
    });
    let session_opts = SessionOptions::default()
        .creds(creds)
        .user_agent(format!("camcheck/{}", env!("CARGO_PKG_VERSION")));

    let to = opts.connect_timeout;
    let mut session = match tokio::time::timeout(
        to,
        retina::client::Session::describe(cam.address.url.clone(), session_opts),
    )
    .await
    {
        Err(_) => {
            return fail(
                result,
                format!(
                    "no answer from the camera within {} s (is the address right and the camera on the network?)",
                    to.as_secs()
                ),
            );
        }
        Ok(Err(e)) => return fail(result, format!("could not get the stream description: {e}")),
        Ok(Ok(s)) => s,
    };

    let streams = session.streams();
    let video_idx = streams
        .iter()
        .position(|s| {
            s.media() == "video"
                && matches!(
                    s.encoding_name().to_ascii_lowercase().as_str(),
                    "h264" | "h265"
                )
        })
        .or_else(|| streams.iter().position(|s| s.media() == "video"));
    let Some(video_idx) = video_idx else {
        let offered: Vec<String> = streams
            .iter()
            .map(|s| format!("{}/{}", s.media(), s.encoding_name()))
            .collect();
        return fail(
            result,
            format!(
                "the camera offers no video stream (it offers: {})",
                if offered.is_empty() {
                    "nothing".to_string()
                } else {
                    offered.join(", ")
                }
            ),
        );
    };
    let vs = &streams[video_idx];
    let mut info = StreamInfo {
        codec: codec_name(vs.encoding_name()),
        codec_detail: None,
        width: None,
        height: None,
        declared_fps_in_stream: None,
        declared_fps_in_description: vs.framerate().map(|f| f as f64),
        server_tool: session.tool().map(|t| redactor.clean(&format!("{t:?}"))),
        other_streams: streams
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != video_idx)
            .map(|(_, s)| format!("{}/{}", s.media(), s.encoding_name()))
            .collect(),
    };
    fill_params(&mut info, vs.parameters());
    result.info = Some(info.clone());

    let transport = match opts.transport {
        TransportChoice::Tcp => Transport::Tcp(TcpTransportOptions::default()),
        TransportChoice::Udp => Transport::Udp(UdpTransportOptions::default()),
    };
    match tokio::time::timeout(
        to,
        session.setup(video_idx, SetupOptions::default().transport(transport)),
    )
    .await
    {
        Err(_) => {
            return fail(
                result,
                "the camera did not answer the SETUP request in time".into(),
            );
        }
        Ok(Err(e)) => {
            return fail(
                result,
                format!("the camera refused to set up the video stream: {e}"),
            );
        }
        Ok(Ok(())) => {}
    }
    let playing = match tokio::time::timeout(to, session.play(PlayOptions::default())).await {
        Err(_) => {
            return fail(
                result,
                "the camera did not answer the PLAY request in time".into(),
            );
        }
        Ok(Err(e)) => {
            return fail(
                result,
                format!("the camera refused to start the stream: {e}"),
            );
        }
        Ok(Ok(p)) => p,
    };
    let mut demuxed = match playing.demuxed() {
        Ok(d) => d,
        Err(e) => {
            return fail(
                result,
                format!(
                    "camcheck cannot read this kind of video stream ({}): {e}",
                    info.codec
                ),
            );
        }
    };

    let started = Instant::now();
    let measure_from = started + opts.warmup;
    let measure_until = measure_from + opts.duration;
    log(&format!(
        "connected, {} stream; warming up {:.0} s, then measuring {:.0} s",
        info.codec,
        opts.warmup.as_secs_f64(),
        opts.duration.as_secs_f64()
    ));

    let end_reason;
    let end_message;
    loop {
        let now = Instant::now();
        if !opts.first_frame_only && now >= measure_until {
            end_reason = EndReason::Completed;
            end_message = "ran for the full time".to_string();
            break;
        }
        let wait = if opts.first_frame_only {
            opts.stall_timeout
        } else {
            opts.stall_timeout
                .min(measure_until.saturating_duration_since(now) + Duration::from_millis(1))
        };
        let item = tokio::select! {
            r = tokio::time::timeout(wait, demuxed.next()) => r,
            _ = stop.changed() => {
                end_reason = EndReason::StoppedByUser;
                end_message = "stopped early by the user (Ctrl-C)".to_string();
                break;
            }
        };
        let arrival = Instant::now();
        match item {
            Err(_) => {
                if !opts.first_frame_only && arrival >= measure_until {
                    continue; // time is up; the top of the loop ends the run normally
                }
                end_reason = EndReason::Stalled;
                end_message = format!(
                    "no video arrived for {:.0} s, so the measurement was stopped",
                    opts.stall_timeout.as_secs_f64()
                );
                break;
            }
            Ok(None) => {
                end_reason = EndReason::StreamEnded;
                end_message = "the camera closed the stream before the time was up".to_string();
                break;
            }
            Ok(Some(Err(e))) => {
                end_reason = EndReason::Error;
                end_message = redactor.clean(&format!("the stream failed: {e}"));
                break;
            }
            Ok(Some(Ok(CodecItem::VideoFrame(f)))) => {
                if f.stream_id() != video_idx {
                    continue;
                }
                if f.has_new_parameters() {
                    if result.info.as_ref().and_then(|i| i.width).is_some() {
                        result.parameter_changes += 1;
                    }
                    fill_params(&mut info, demuxed.streams()[video_idx].parameters());
                    result.info = Some(info.clone());
                }
                if result.info.as_ref().and_then(|i| i.width).is_none() {
                    fill_params(&mut info, demuxed.streams()[video_idx].parameters());
                    result.info = Some(info.clone());
                }
                if opts.first_frame_only {
                    end_reason = EndReason::Completed;
                    end_message = "first frame received".to_string();
                    break;
                }
                if arrival < measure_from {
                    continue;
                }
                let ts = f.timestamp();
                result.frames.push(FrameRecord {
                    rtp_ts: ts.timestamp(),
                    clock_rate: ts.clock_rate().get(),
                    arrival_s: arrival.duration_since(t0).as_secs_f64(),
                    bytes: f.data().len() as u64,
                    key: f.is_random_access_point(),
                    lost_packets: u32::from(f.loss()),
                });
                counter.fetch_add(1, Ordering::Relaxed);
            }
            Ok(Some(Ok(_))) => {} // audio, metadata, control reports: not measured
        }
    }
    let end_at = Instant::now().min(measure_until);
    result.measured_for_s = end_at.saturating_duration_since(measure_from).as_secs_f64();
    result.end = end_reason;
    result.end_message = end_message;
    // Dropping the session closes the connection; retina sends TEARDOWN where needed.
    drop(demuxed);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codec_names() {
        assert_eq!(codec_name("H264"), "H.264");
        assert_eq!(codec_name("h265"), "H.265");
        assert_eq!(codec_name("jpeg"), "JPEG");
    }
}
