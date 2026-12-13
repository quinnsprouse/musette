use super::{Failure, Label};
use objc2::{AnyThread, rc::autoreleasepool};
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGImage;
use objc2_foundation::{NSArray, NSDictionary, NSString};
use objc2_vision::{
    VNImageRequestHandler, VNRecognizeTextRequest, VNRequest, VNRequestTextRecognitionLevel,
};

const HEAD: (f64, f64) = (0.67, 0.36);
const SIDEBAR: (f64, f64) = (0.244, 0.77);
const MIN_HEIGHT: f32 = 0.012;
const MIN_CONFIDENCE: f32 = 0.55;
const MAX_LINES: usize = 96;
const MAX_LENGTH: usize = 96;

pub(super) struct Frame(pub(super) CFRetained<CGImage>);

// SAFETY: the system's CGImage is immutable, independently retained and read on one worker only. No window or AppKit view crosses queues.
unsafe impl Send for Frame {}

impl Frame {
    pub(super) fn read(self, profile: bool) -> Result<Vec<Label>, Failure> {
        autoreleasepool(|_| {
            // SAFETY: the image lives through the synchronous request. The empty dictionary has no options of an incorrect type.
            let handler = unsafe {
                VNImageRequestHandler::initWithCGImage_options(
                    VNImageRequestHandler::alloc(),
                    &self.0,
                    &NSDictionary::new(),
                )
            };
            recognize(&handler, profile)
        })
    }
}

// why: offline replay uses the very same Vision request as capture, without a permission prompt or a running game.
#[cfg(debug_assertions)]
pub fn replay(bytes: &[u8]) -> Result<Vec<Label>, Failure> {
    use objc2_foundation::NSData;
    const MAX_IMAGE_BYTES: usize = 16 * 1024 * 1024;
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(Failure::Image);
    }
    autoreleasepool(|_| {
        let handler = VNImageRequestHandler::initWithData_options(
            VNImageRequestHandler::alloc(),
            &NSData::with_bytes(bytes),
            &NSDictionary::new(),
        );
        recognize(&handler, true)
    })
}

// why: keep the original crop for the clock and watts. Only an open bar without a plan needs the longer list at the left of that same frame. An unreadable list must never cost the countdown.
fn recognize(handler: &VNImageRequestHandler, profile: bool) -> Result<Vec<Label>, Failure> {
    let mut head = region(handler, HEAD)?;
    head.retain(|word| {
        word.center_y <= 0.32
            && word.center_x <= 0.66
            && (word.center_x >= 0.28
                || word
                    .text
                    .trim()
                    .to_ascii_lowercase()
                    .starts_with("finish in "))
    });
    if profile && let Ok(side) = region(handler, SIDEBAR) {
        let room = MAX_LINES.saturating_sub(head.len());
        head.extend(
            side.into_iter()
                .filter(|word| {
                    !word
                        .text
                        .trim()
                        .to_ascii_lowercase()
                        .starts_with("finish in ")
                })
                .take(room),
        );
    }
    Ok(head)
}

fn region(
    handler: &VNImageRequestHandler,
    (width, height): (f64, f64),
) -> Result<Vec<Label>, Failure> {
    let request = VNRecognizeTextRequest::new();
    request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
    request.setUsesLanguageCorrection(false);
    request.setRecognitionLanguages(&NSArray::from_slice(&[&*NSString::from_str("en-US")]));
    request.setMinimumTextHeight(MIN_HEIGHT);
    let region = CGRect::new(CGPoint::new(0.0, 1.0 - height), CGSize::new(width, height));
    // SAFETY: the region is a non-empty rectangle within the unit image.
    unsafe { request.setRegionOfInterest(region) };
    let requests = NSArray::<VNRequest>::from_slice(&[&request]);
    handler
        .performRequests_error(&requests)
        .map_err(|_error| Failure::Recognition)?;
    let matches = request.results().ok_or(Failure::Recognition)?;
    Ok(matches
        .iter()
        .take(MAX_LINES)
        .filter_map(|observation| {
            let word = observation.topCandidates(1).firstObject()?;
            if word.confidence() < MIN_CONFIDENCE || word.string().length() > MAX_LENGTH {
                return None;
            }
            // SAFETY: this observation belongs to the completed request. Vision reports a normalized box within its region, measured up from the bottom.
            let rect = unsafe { observation.boundingBox() };
            let center_x = (rect.origin.x + rect.size.width / 2.0) * width;
            let center_y = (1.0 - rect.origin.y - rect.size.height / 2.0) * height;
            Some(Label {
                text: word.string().to_string(),
                center_x,
                center_y,
                height: rect.size.height * height,
            })
        })
        .collect())
}
