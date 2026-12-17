import AppKit
import XCTest
@testable import MusicLinks

final class ConverterTests: XCTestCase {
    @MainActor
    func testNewClipboardReplacesPreviousLink() async {
        let model = ConverterModel()
        model.acceptClipboard("https://youtu.be/first")
        model.acceptClipboard("https://open.qobuz.com/track/123")
        XCTAssertTrue(model.isLoading)
        model.acceptClipboard("texto comum")
        XCTAssertEqual(model.input, "https://open.qobuz.com/track/123")
        model.edit("")
        XCTAssertFalse(model.isLoading)
    }

    @MainActor
    func testPasteStartsWithoutEnter() async {
        let started = expectation(description: "conversão")
        let model = ConverterModel { text in
            XCTAssertEqual(text, "https://youtu.be/second")
            started.fulfill()
            throw ResolveError.metadataUnavailable
        }
        model.edit("https://youtu.be/first")
        model.edit("https://youtu.be/second")
        await fulfillment(of: [started], timeout: 2)
    }

    @MainActor
    func testResizingKeepsPanelAtMenuBar() async throws {
        let bar = NSStatusBar.system
        let item = bar.statusItem(withLength: NSStatusItem.squareLength)
        defer { bar.removeStatusItem(item) }
        let button = try XCTUnwrap(item.button)
        button.title = "♫"
        let model = ConverterModel()
        let popover = MenuController.makePopover(model: model)
        defer { popover.close() }
        let info = MediaInfo(kind: .song, title: "Creep", artist: "Radiohead")
        let option = LinkOption(url: URL(string: "https://example.org")!, title: info.title, artist: info.artist)
        let result = Resolution(info: info, links: Service.allCases.map {
            ServiceLink(service: $0, options: [option], isSearchFallback: false)
        })
        model.resolution = result
        try await Task.sleep(nanoseconds: 200_000_000)
        popover.show(relativeTo: button.bounds, of: button, preferredEdge: .minY)
        try await Task.sleep(nanoseconds: 300_000_000)
        let window = try XCTUnwrap(popover.contentViewController?.view.window)
        let initial = window.frame
        XCTAssertGreaterThan(initial.height, 240)
        for loading in [true, false] {
            model.isLoading = loading
            model.resolution = loading ? nil : result
            try await Task.sleep(nanoseconds: 300_000_000)
            XCTAssertEqual(window.frame.maxY, initial.maxY, accuracy: 1)
            if loading { XCTAssertLessThan(window.frame.height, initial.height - 80) }
            else { XCTAssertEqual(window.frame.height, initial.height, accuracy: 1) }
        }
    }
}
