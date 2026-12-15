enum ClockFormat {
    private static let secondsPerMinute = 60
    private static let secondsPerHour = 3_600

    static func hoursMinutesSeconds(_ seconds: Double) -> String {
        let total = wholeSeconds(seconds)
        let hours = total / secondsPerHour
        let minutes = total / secondsPerMinute % secondsPerMinute
        return "\(twoDigits(hours)):\(twoDigits(minutes)):\(twoDigits(total % secondsPerMinute))"
    }

    static func minutesSeconds(_ seconds: Double) -> String {
        let total = wholeSeconds(seconds)
        return "\(twoDigits(total / secondsPerMinute)):\(twoDigits(total % secondsPerMinute))"
    }

    private static func wholeSeconds(_ seconds: Double) -> Int {
        seconds.isFinite ? Int(max(seconds, 0)) : 0
    }

    private static func twoDigits(_ value: Int) -> String {
        value < 10 ? "0\(value)" : "\(value)"
    }
}
