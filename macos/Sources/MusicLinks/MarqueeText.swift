import SwiftUI

/// Texto de uma linha que, quando não cabe, rola em loop: espera no início, dá uma volta completa
/// (o texto reaparece depois de um espaço) e para de novo na posição original.
struct MarqueeText: View {
    let text: String
    var font: Font = .callout
    var pause: Double = 2
    /// Pontos por segundo.
    var speed: Double = 30
    /// Espaço entre o fim do texto e o começo da próxima cópia.
    var gap: CGFloat = 40

    @State private var textWidth: CGFloat = 0
    @State private var containerWidth: CGFloat = 0
    @State private var offset: CGFloat = 0

    private var overflows: Bool { textWidth > containerWidth + 1 }

    var body: some View {
        // O Text invisível define a altura da linha e ocupa toda a largura disponível.
        Text(text)
            .font(font)
            .lineLimit(1)
            .hidden()
            .frame(maxWidth: .infinity, alignment: .leading)
            .overlay(alignment: .leading) {
                GeometryReader { container in
                    HStack(spacing: gap) {
                        label.background(GeometryReader { measured in
                            Color.clear.preference(key: WidthKey.self, value: measured.size.width)
                        })
                        if overflows { label }
                    }
                    .fixedSize()
                    .offset(x: offset)
                    .onAppear { containerWidth = container.size.width }
                    .onChange(of: container.size.width) { containerWidth = $0 }
                }
                .clipped()
            }
            .onPreferenceChange(WidthKey.self) { textWidth = $0 }
            .task(id: "\(text)|\(textWidth)|\(containerWidth)") { await scroll() }
    }

    private var label: some View {
        Text(text).font(font).lineLimit(1).fixedSize()
    }

    private func scroll() async {
        resetOffset()
        guard overflows else { return }
        // Ao andar texto + espaço, a segunda cópia ocupa exatamente o lugar da primeira:
        // voltar o offset para zero não muda nada na tela.
        let distance = textWidth + gap
        let duration = Double(distance) / speed

        while !Task.isCancelled {
            try? await Task.sleep(nanoseconds: UInt64(pause * 1_000_000_000))
            guard !Task.isCancelled else { return }
            withAnimation(.linear(duration: duration)) { offset = -distance }
            try? await Task.sleep(nanoseconds: UInt64(duration * 1_000_000_000))
            guard !Task.isCancelled else { return }
            resetOffset()
        }
    }

    private func resetOffset() {
        var transaction = Transaction()
        transaction.disablesAnimations = true
        withTransaction(transaction) { offset = 0 }
    }
}

private struct WidthKey: PreferenceKey {
    static var defaultValue: CGFloat = 0
    static func reduce(value: inout CGFloat, nextValue: () -> CGFloat) {
        value = max(value, nextValue())
    }
}
