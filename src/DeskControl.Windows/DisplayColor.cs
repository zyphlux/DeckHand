using System.Runtime.InteropServices;

namespace DeskControl;
public static class DisplayColor
{
    // SDR write interop follows Twinkle Tray's windows-hdr module (see THIRD-PARTY-NOTICES.md).
    // Private Windows request: keep isolated and always validate mode and read back.
    public static double PercentToNits(double percent)
    {
        if (!double.IsFinite(percent) || percent < 0 || percent > 100) throw new ArgumentOutOfRangeException(nameof(percent));
        return 80 + Math.Round(percent, MidpointRounding.AwayFromZero) * 4;
    }
    public static void SetSdrBrightness(string devicePath, double percent)
    {
        double nits = PercentToNits(percent);
        var matches = Read().Values.Where(s => s.DevicePath == devicePath).ToList();
        if (matches.Count != 1 || matches[0].Mode != "HDR" || matches[0].SdrWhiteNits == null)
            throw new InvalidOperationException("目标 HDR 屏幕不可用或映射不明确，请刷新");
        ReadCore(devicePath, nits);
        for (int attempt = 0; attempt < 4; attempt++)
        {
            var actual = Read().Values.FirstOrDefault(s => s.DevicePath == devicePath);
            if (actual?.Mode != "HDR") throw new InvalidOperationException("显示模式已改变，SDR 调整停止");
            if (actual.SdrWhiteNits is double value && Math.Abs(value - nits) < 0.1) return;
            Thread.Sleep(100);
        }
        throw new InvalidOperationException("SDR 白电平写入后回读不一致，请刷新");
    }
    public static Dictionary<string, ColorState> Read() => ReadCore(null, null);
    static Dictionary<string, ColorState> ReadCore(string? writeTarget, double? writeNits)
    {
        var result = new Dictionary<string, ColorState>(StringComparer.OrdinalIgnoreCase);
        for (int attempt = 0; attempt < 3; attempt++)
        {
            int error = GetDisplayConfigBufferSizes(2, out var pathCount, out var modeCount);
            if (error != 0) throw new InvalidOperationException("显示拓扑读取失败：" + error);
            var paths = new DisplayPath[pathCount]; var modes = new DisplayMode[modeCount];
            error = QueryDisplayConfig(2, ref pathCount, paths, ref modeCount, modes, IntPtr.Zero);
            if (error == 122) continue;
            if (error != 0) throw new InvalidOperationException("显示拓扑读取失败：" + error);
            bool written = false;
            for (int i = 0; i < pathCount; i++)
            {
                var path = paths[i];
                var source = new SourceName { Header = Header.Create(1, Marshal.SizeOf<SourceName>(), path.SourceAdapter, path.SourceId) };
                if (GetSource(ref source) != 0) continue;
                var target = new TargetName { Header = Header.Create(2, Marshal.SizeOf<TargetName>(), path.TargetAdapter, path.TargetId) };
                int nameError = GetTarget(ref target);
                var advanced = new AdvancedInfo { Header = Header.Create(15, Marshal.SizeOf<AdvancedInfo>(), path.TargetAdapter, path.TargetId) };
                int colorError = GetAdvanced(ref advanced);
                string mode = colorError == 0 ? advanced.ActiveMode switch { 0 => "SDR", 1 => "WCG", 2 => "HDR", _ => "Unknown" } : "Unknown";
                var white = new WhiteLevel { Header = Header.Create(11, Marshal.SizeOf<WhiteLevel>(), path.TargetAdapter, path.TargetId) };
                int whiteError = mode == "HDR" ? GetWhite(ref white) : 0;
                if (writeTarget != null && nameError == 0 && target.Path == writeTarget)
                {
                    if (mode != "HDR" || whiteError != 0) throw new InvalidOperationException("HDR 状态已改变，无法设置 SDR 亮度");
                    var request = new SetWhiteLevel { Header = Header.Create(0xFFFFFFEE, Marshal.SizeOf<SetWhiteLevel>(), path.TargetAdapter, path.TargetId), Value = (uint)(writeNits!.Value * 1000 / 80), FinalValue = 1 };
                    int writeError = SetWhite(ref request);
                    if (writeError != 0) throw new InvalidOperationException("Windows 拒绝 SDR 白电平设置：" + writeError);
                    written = true;
                }
                var state = new ColorState(mode, colorError == 0 ? (advanced.Flags & 16) != 0 : null,
                    mode == "HDR" && whiteError == 0 ? white.Value * 80d / 1000d : null,
                    colorError != 0 ? "无法精确识别 HDR/WCG：" + colorError : whiteError != 0 ? "SDR 白电平读取失败：" + whiteError : null)
                    { DevicePath = nameError == 0 ? target.Path : null, FriendlyName = nameError == 0 ? target.FriendlyName : null };
                // Cloned sources can map to multiple targets. Never attach one target's value to another.
                if (result.ContainsKey(source.Name)) result[source.Name] = new("Unknown", null, null, "复制显示存在多个目标，暂不映射 SDR 白电平");
                else result.Add(source.Name, state);
            }
            if (writeTarget != null && !written) throw new InvalidOperationException("目标显示器已断开");
            return result;
        }
        throw new InvalidOperationException("显示拓扑正在变化，请刷新");
    }
    [StructLayout(LayoutKind.Sequential)] struct Luid { public uint Low; public int High; }
    [StructLayout(LayoutKind.Sequential)] struct Header
    {
        public uint Type, Size; public Luid Adapter; public uint Id;
        public static Header Create(uint type, int size, Luid adapter, uint id) => new() { Type=type, Size=(uint)size, Adapter=adapter, Id=id };
    }
    [StructLayout(LayoutKind.Explicit, Size=72)] struct DisplayPath
    {
        [FieldOffset(0)] public Luid SourceAdapter;
        [FieldOffset(8)] public uint SourceId;
        [FieldOffset(20)] public Luid TargetAdapter;
        [FieldOffset(28)] public uint TargetId;
    }
    [StructLayout(LayoutKind.Explicit, Size=64)] struct DisplayMode { [FieldOffset(0)] public uint Type; }
    [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)] struct SourceName { public Header Header; [MarshalAs(UnmanagedType.ByValTStr, SizeConst=32)] public string Name; }
    [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)] struct TargetName
    {
        public Header Header; public uint Flags, Technology; public ushort Manufacturer, Product; public uint Connector;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst=64)] public string FriendlyName;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst=128)] public string Path;
    }
    [StructLayout(LayoutKind.Sequential)] struct AdvancedInfo { public Header Header; public uint Flags, Encoding, BitsPerChannel, ActiveMode; }
    [StructLayout(LayoutKind.Sequential)] struct WhiteLevel { public Header Header; public uint Value; }
    [StructLayout(LayoutKind.Sequential, Pack=4)] struct SetWhiteLevel { public Header Header; public uint Value; public byte FinalValue; }
    [DllImport("user32.dll")] static extern int GetDisplayConfigBufferSizes(uint flags, out uint paths, out uint modes);
    [DllImport("user32.dll")] static extern int QueryDisplayConfig(uint flags, ref uint pathCount, [Out] DisplayPath[] paths, ref uint modeCount, [Out] DisplayMode[] modes, IntPtr topology);
    [DllImport("user32.dll", EntryPoint="DisplayConfigGetDeviceInfo")] static extern int GetSource(ref SourceName info);
    [DllImport("user32.dll", EntryPoint="DisplayConfigGetDeviceInfo")] static extern int GetAdvanced(ref AdvancedInfo info);
    [DllImport("user32.dll", EntryPoint="DisplayConfigGetDeviceInfo")] static extern int GetWhite(ref WhiteLevel info);
    [DllImport("user32.dll", EntryPoint="DisplayConfigGetDeviceInfo")] static extern int GetTarget(ref TargetName info);
    [DllImport("user32.dll", EntryPoint="DisplayConfigSetDeviceInfo")] static extern int SetWhite(ref SetWhiteLevel info);
}

