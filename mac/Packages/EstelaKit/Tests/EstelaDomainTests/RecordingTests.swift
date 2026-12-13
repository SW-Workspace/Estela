@testable import EstelaDomain
import Foundation
import Testing

struct RecordingTests {
    private func recording(events: [PointerEvent] = [], zooms: [Zoom] = []) -> Recording {
        Recording(
            title: "Demo",
            size: PixelSize(width: 1920, height: 1080),
            frameRate: .sixty,
            duration: seconds(5),
            audio: .absent,
            recordedAt: Date(timeIntervalSince1970: 0),
            events: events,
            zooms: zooms
        )
    }

    @Test func acceptsOrderedEventsAndValidZooms() throws {
        let zoom = Zoom(range: TimeRange(start: .zero, end: seconds(2)), level: 2)
        try recording(events: [move(0, 1, 1), click(10)], zooms: [zoom]).validate()
    }

    @Test func rejectsUnorderedEvents() {
        #expect(throws: DomainError.invalidRecording) {
            try recording(events: [move(20, 1, 1), move(10, 1, 1)]).validate()
        }
    }

    @Test(arguments: [
        Zoom(range: TimeRange(start: seconds(1), end: seconds(1)), level: 2),
        Zoom(range: TimeRange(start: .zero, end: seconds(6)), level: 2),
        Zoom(range: TimeRange(start: .zero, end: seconds(1)), level: 4),
        Zoom(range: TimeRange(start: .zero, end: seconds(1)), level: .nan),
    ])
    func rejectsInvalidZooms(zoom: Zoom) {
        #expect(throws: DomainError.invalidRecording) {
            try recording(zooms: [zoom]).validate()
        }
    }

    @Test func encodesEventsAsCompactLines() throws {
        let events = [move(1, 2, 3), click(4), PointerEvent(time: Time(milliseconds: 5), kind: .up(.right))]
        let encoder = JSONEncoder()
        encoder.outputFormatting = .sortedKeys
        let lines = try events.map { try #require(String(bytes: try encoder.encode($0), encoding: .utf8)) }
        #expect(lines == [
            #"{"t":1000000,"type":"move","x":2,"y":3}"#,
            #"{"button":"left","t":4000000,"type":"down"}"#,
            #"{"button":"right","t":5000000,"type":"up"}"#,
        ])
        let decoded = try lines.map { try JSONDecoder().decode(PointerEvent.self, from: Data($0.utf8)) }
        #expect(decoded == events)
    }
}
