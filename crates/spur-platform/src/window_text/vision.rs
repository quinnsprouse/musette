use super::{Failure, Label};
use objc2::{AnyThread, rc::autoreleasepool};
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGImage;
use objc2_foundation::{NSArray, NSDictionary, NSString};
use objc2_vision::{
    VNImageRequestHandler, VNRecognizeTextRequest, VNRequest, VNRequestTextRecognitionLevel,
};

const WIDTH: f64 = 0.67;
const HEIGHT: f64 = 0.36;
const MIN_HEIGHT: f32 = 0.012;
const MIN_CONFIDENCE: f32 = 0.55;
const MAX_LINES: usize = 96;
const MAX_LENGTH: usize = 96;

pub(super) struct Frame(pub(super) CFRetained<CGImage>);

// SAFETY: the system's CGImage is immutable, independently retained and read on one worker only. No window or AppKit view crosses queues.
unsafe impl Send for Frame {}

impl Frame {
    pub(super) fn read(self) -> Result<Vec<Label>, Failure> {
        autoreleasepool(|_| {
            // SAFETY: the image lives through the synchronous request. The empty dictionary has no options of an incorrect type.
            let handler = unsafe {
                VNImageRequestHandler::initWithCGImage_options(
                    VNImageRequestHandler::alloc(),
                    &self.0,
                    &NSDictionary::new(),
                )
            };
            recognize(&handler)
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
        recognize(&handler)
    })
}

fn recognize(handler: &VNImageRequestHandler) -> Result<Vec<Label>, Failure> {
    let request = VNRecognizeTextRequest::new();
    request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
    request.setUsesLanguageCorrection(false);
    request.setRecognitionLanguages(&NSArray::from_slice(&[&*NSString::from_str("en-US")]));
    request.setMinimumTextHeight(MIN_HEIGHT);
    let region = CGRect::new(CGPoint::new(0.0, 1.0 - HEIGHT), CGSize::new(WIDTH, HEIGHT));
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
            let center_x = (rect.origin.x + rect.size.width / 2.0) * WIDTH;
            let center_y = (1.0 - rect.origin.y - rect.size.height / 2.0) * HEIGHT;
            if center_x > 0.66 || center_y > 0.32 {
                return None;
            }
            Some(Label {
                text: word.string().to_string(),
                center_x,
                center_y,
                height: rect.size.height * HEIGHT,
            })
        })
        .collect())
}
