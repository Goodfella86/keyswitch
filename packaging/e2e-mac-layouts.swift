// The two layouts packaging/e2e-mac.command types in, on a Mac that has none of them yet (a runner of GitHub): the Latin one
// first and picked, the Russian one after it. A person turns them on in the settings of the keyboard.
import Carbon

let wanted = ["com.apple.keylayout.ABC", "com.apple.keylayout.Russian"]

func sources(_ filter: [CFString: Any], installed: Bool) -> [TISInputSource] {
    TISCreateInputSourceList(filter as CFDictionary, installed)?.takeRetainedValue() as? [TISInputSource] ?? []
}

func name(_ source: TISInputSource) -> String {
    guard let value = TISGetInputSourceProperty(source, kTISPropertyInputSourceID) else { return "" }
    return Unmanaged<CFString>.fromOpaque(value).takeUnretainedValue() as String
}

func enabledLayouts() -> [String] {
    sources([kTISPropertyInputSourceType: kTISTypeKeyboardLayout as Any], installed: false).map(name)
}

for id in wanted {
    guard let layout = sources([kTISPropertyInputSourceID: id], installed: true).first else {
        print("\(id) is not on this system")
        exit(1)
    }
    TISEnableInputSource(layout)
}
for layout in sources([kTISPropertyInputSourceType: kTISTypeKeyboardLayout as Any], installed: false) where !wanted.contains(name(layout)) {
    TISDisableInputSource(layout)
}
if let latin = sources([kTISPropertyInputSourceID: wanted[0]], installed: false).first {
    TISSelectInputSource(latin)
}
print("layouts: \(enabledLayouts().joined(separator: ", "))")
exit(enabledLayouts() == wanted ? 0 : 1)
