using System.Runtime.InteropServices;

namespace DeskControl;
public static class Displays
{
    static readonly object DeviceGate = new();
    public static void PlaceHalf(IntPtr window, bool bottom)
    {
        var info = new MonitorInfo { Size = Marshal.SizeOf<MonitorInfo>() };
        if (!GetMonitorInfo(MonitorFromWindow(window, 2), ref info)) return;
        var height = (info.Work.Bottom - info.Work.Top) / 2;
        SetWindowPos(window, IntPtr.Zero, info.Work.Left, info.Work.Top + (bottom ? height : 0), info.Work.Right-info.Work.Left, bottom ? info.Work.Bottom-info.Work.Top-height : height, 0x0014);
    }
    public static List<DisplayItem> Read() { lock (DeviceGate) return Scan(null, null); }
    public static double SetSdrBrightness(string id, double percent)
    { lock (DeviceGate) { DisplayColor.SetSdrBrightness(id, percent); return (DisplayColor.PercentToNits(percent)-80)/4; } }
    public static uint PercentToRaw(double percent, uint minimum, uint maximum)
    {
        if (!double.IsFinite(percent) || percent < 0 || percent > 100 || maximum <= minimum) throw new ArgumentOutOfRangeException(nameof(percent));
        return minimum + (uint)Math.Round((maximum-minimum) * percent / 100, MidpointRounding.AwayFromZero);
    }
    public static double SetHardwarePercent(string id, double percent)
    {
        lock (DeviceGate)
        {
            var current = Scan(null, null).SingleOrDefault(d => d.Id == id) ?? throw new InvalidOperationException("显示器已离线");
            uint raw = PercentToRaw(percent, current.Minimum, current.Maximum);
            SetBrightness(id, raw);
            return 100d * (raw-current.Minimum) / (current.Maximum-current.Minimum);
        }
    }
    public static void SetBrightness(string id, uint value)
    {
        lock (DeviceGate)
        {
        var results = Scan(id, value);
        var item = results.FirstOrDefault(d => d.Id == id) ?? throw new InvalidOperationException("显示器已离线");
        if (item.Error != null) throw new InvalidOperationException(item.Error);
        if (!item.BrightnessSupported) throw new InvalidOperationException("显示器不支持亮度读取");
        if (item.Current != value) throw new InvalidOperationException("亮度回读与目标不一致，请刷新确认");
        }
    }
    static List<DisplayItem> Scan(string? target, uint? value)
    {
        var result = new List<DisplayItem>();
        Dictionary<string, ColorState> colors;
        string? colorError = null;
        try { colors = DisplayColor.Read(); }
        catch (Exception ex) { colors = new(); colorError = ex.Message; }
        EnumDisplayMonitors(IntPtr.Zero, IntPtr.Zero, (IntPtr monitor, IntPtr dc, ref Rect rect, IntPtr data) =>
        {
            var info = new MonitorInfo { Size = Marshal.SizeOf<MonitorInfo>() };
            if (!GetMonitorInfo(monitor, ref info)) return true;
            var color = colors.GetValueOrDefault(info.Device) ?? new("Unknown", null, null, colorError ?? "未匹配到显示目标");
            string name = string.IsNullOrWhiteSpace(color.FriendlyName) ? info.Device : color.FriendlyName;
            if (!GetNumberOfPhysicalMonitorsFromHMONITOR(monitor, out var count) || count == 0)
            { result.Add(new(color.DevicePath ?? info.Device, name, info.Work.Left, info.Work.Top, info.Work.Right-info.Work.Left, info.Work.Bottom-info.Work.Top, false, 0, 0, 0, "无 DDC/CI 物理显示器接口") { Color = color }); return true; }
            var physical = new PhysicalMonitor[count];
            if (!GetPhysicalMonitorsFromHMONITOR(monitor, count, physical)) return true;
            try
            {
                for (int i = 0; i < physical.Length; i++)
                {
                    var id = count == 1 && color.DevicePath != null ? color.DevicePath : info.Device + ":" + i; string? error = null;
                    bool supported = GetMonitorBrightness(physical[i].Handle, out var min, out var current, out var max);
                    bool useVcp = false;
                    if (!supported)
                    {
                        min = 0; useVcp = true;
                        supported = GetVCPFeatureAndVCPFeatureReply(physical[i].Handle, 0x10, out _, out current, out max);
                    }
                    supported = supported && max > min && current >= min && current <= max;
                    // Multiple targets/physical handles cannot be safely matched by index.
                    bool writable = count == 1 && color.DevicePath != null;
                    if (id == target && value.HasValue)
                    {
                        if (!writable || !supported || value < min || value > max) error = "映射不明确、不支持或亮度超出范围";
                        else if (!(useVcp ? SetVCPFeature(physical[i].Handle, 0x10, value.Value) : SetMonitorBrightness(physical[i].Handle, value.Value))) error = "亮度写入失败：" + Marshal.GetLastWin32Error();
                        else
                        {
                            for (int retry = 0; retry < 4; retry++)
                            {
                                Thread.Sleep(80);
                                bool read = useVcp ? GetVCPFeatureAndVCPFeatureReply(physical[i].Handle, 0x10, out _, out current, out max) : GetMonitorBrightness(physical[i].Handle, out min, out current, out max);
                                error = read ? null : "写入后无法回读";
                                if (read && current == value) break;
                            }
                        }
                    }
                    result.Add(new(id, name, info.Work.Left, info.Work.Top, info.Work.Right-info.Work.Left, info.Work.Bottom-info.Work.Top, supported && writable, min, current, max, error ?? (!writable ? "物理显示器映射不明确，硬件控制已禁用" : null)) { Color = color });
                }
            }
            finally { DestroyPhysicalMonitors(count, physical); }
            return true;
        }, IntPtr.Zero);
        return result;
    }
    delegate bool MonitorCallback(IntPtr monitor, IntPtr dc, ref Rect rect, IntPtr data);
    [DllImport("user32.dll")] static extern IntPtr MonitorFromWindow(IntPtr window, uint flags);
    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);
    [StructLayout(LayoutKind.Sequential)] struct Rect { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)] struct MonitorInfo { public int Size; public Rect Monitor, Work; public uint Flags; [MarshalAs(UnmanagedType.ByValTStr, SizeConst=32)] public string Device; }
    [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)] struct PhysicalMonitor { public IntPtr Handle; [MarshalAs(UnmanagedType.ByValTStr, SizeConst=128)] public string Description; }
    [DllImport("user32.dll")] static extern bool EnumDisplayMonitors(IntPtr dc, IntPtr clip, MonitorCallback callback, IntPtr data);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern bool GetMonitorInfo(IntPtr monitor, ref MonitorInfo info);
    [DllImport("dxva2.dll", SetLastError=true)] static extern bool GetNumberOfPhysicalMonitorsFromHMONITOR(IntPtr monitor, out uint count);
    [DllImport("dxva2.dll", SetLastError=true)] static extern bool GetPhysicalMonitorsFromHMONITOR(IntPtr monitor, uint count, [Out] PhysicalMonitor[] monitors);
    [DllImport("dxva2.dll", SetLastError=true)] static extern bool GetMonitorBrightness(IntPtr monitor, out uint min, out uint current, out uint max);
    [DllImport("dxva2.dll", SetLastError=true)] static extern bool SetMonitorBrightness(IntPtr monitor, uint value);
    [DllImport("dxva2.dll", SetLastError=true)] static extern bool GetVCPFeatureAndVCPFeatureReply(IntPtr monitor, byte code, out uint type, out uint current, out uint maximum);
    [DllImport("dxva2.dll", SetLastError=true)] static extern bool SetVCPFeature(IntPtr monitor, byte code, uint value);
    [DllImport("dxva2.dll")] static extern bool DestroyPhysicalMonitors(uint count, PhysicalMonitor[] monitors);
}

