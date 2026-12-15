import CoreMedia
import EstelaDomain
import ScreenCaptureKit

extension SCStreamConfiguration {
    private static let framesInFlight = 6

    static func recording(size: PixelSize, frameRate: FrameRate, microphone: MicrophoneInput) -> SCStreamConfiguration {
        let configuration = SCStreamConfiguration()
        configuration.width = size.width
        configuration.height = size.height
        configuration.minimumFrameInterval = CMTime(value: 1, timescale: CMTimeScale(frameRate.framesPerSecond))
        configuration.pixelFormat = kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange
        configuration.colorMatrix = CGDisplayStream.yCbCrMatrix_ITU_R_709_2
        configuration.colorSpaceName = CGColorSpace.sRGB
        configuration.showsCursor = false
        configuration.queueDepth = framesInFlight
        switch microphone {
        case .muted:
            configuration.captureMicrophone = false
        case .systemDefault:
            configuration.captureMicrophone = true
        case .device(let id):
            configuration.captureMicrophone = true
            configuration.microphoneCaptureDeviceID = id
        }
        return configuration
    }
}
