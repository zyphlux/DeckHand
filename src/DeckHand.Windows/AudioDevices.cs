using System.Runtime.InteropServices;

namespace DeckHand;
public static class AudioDevices
{
    static readonly Guid VolumeId = new("5CDF2C82-841E-4546-9722-0CF74078229A");
    static void Release(object? value) { if (value != null && Marshal.IsComObject(value)) Marshal.ReleaseComObject(value); }
    static IDevices Enumerator() => (IDevices)new DeviceEnumerator();
    public static AudioSnapshot Read(int flow = 0)
    {
        IDevices? en = null; ICollection? collection = null; IDevice? current = null;
        var items = new List<AudioItem>();
        try
        {
            en = Enumerator(); string defaultId = "";
            if (en.GetDefaultAudioEndpoint(flow, 1, out current) == 0) current.GetId(out defaultId);
            Marshal.ThrowExceptionForHR(en.EnumAudioEndpoints(flow, 1, out collection));
            collection.GetCount(out var count);
            for (uint i = 0; i < count; i++)
            {
                IDevice? device = null; IProperties? props = null;
                try
                {
                    collection.Item(i, out device); device.GetId(out var id);
                    string name = id;
                    if (device.OpenPropertyStore(0, out props) == 0)
                    {
                        var key = new PropertyKey { Format = new Guid("a45c254e-df1c-4efd-8020-67d146a850e0"), Id = 14 };
                        if (props.GetValue(ref key, out var value) == 0)
                        {
                            try { if (value.Type == 31) name = Marshal.PtrToStringUni(value.Pointer) ?? id; }
                            finally { PropVariantClear(ref value); }
                        }
                    }
                    items.Add(new(id, name, id == defaultId));
                }
                finally { Release(props); Release(device); }
            }
            float volume = 0; bool muted = false;
            if (current != null) WithVolume(current, v => { Marshal.ThrowExceptionForHR(v.GetMasterVolumeLevelScalar(out volume)); Marshal.ThrowExceptionForHR(v.GetMute(out muted)); });
            return new(items, volume, muted, null);
        }
        catch (Exception ex) { return new(items, 0, false, ex.Message); }
        finally { Release(current); Release(collection); Release(en); }
    }
    static void WithVolume(IDevice device, Action<IVolume> action)
    {
        object? obj = null;
        try { var iid = VolumeId; Marshal.ThrowExceptionForHR(device.Activate(ref iid, 23, IntPtr.Zero, out obj)); action((IVolume)obj); }
        finally { Release(obj); }
    }
    public static void SetVolume(float value, int flow=0)
    {
        if (!float.IsFinite(value) || value < 0 || value > 1) throw new ArgumentOutOfRangeException(nameof(value));
        var en = Enumerator(); IDevice? device = null;
        try { Marshal.ThrowExceptionForHR(en.GetDefaultAudioEndpoint(flow, 1, out device)); WithVolume(device, v => { var context = Guid.Empty; Marshal.ThrowExceptionForHR(v.SetMasterVolumeLevelScalar(value, ref context)); }); }
        finally { Release(device); Release(en); }
        var snapshot=Read(flow);
        if(snapshot.Error!=null || Math.Abs(snapshot.Volume-value)>0.01)throw new InvalidOperationException("音量回读未确认");
    }
    public static void SetMute(bool mute,int flow)
    {
        var en=Enumerator(); IDevice? device=null;
        try { Marshal.ThrowExceptionForHR(en.GetDefaultAudioEndpoint(flow,1,out device)); WithVolume(device,v=> {var context=Guid.Empty;Marshal.ThrowExceptionForHR(v.SetMute(mute,ref context));}); }
        finally {Release(device);Release(en);}
        var snapshot=Read(flow); if(snapshot.Error!=null || snapshot.Muted!=mute)throw new InvalidOperationException("静音状态回读未确认");
    }
    public static void SetDefault(string id, int flow=0)
    {
        if (!Read(flow).Devices.Any(d => d.Id == id)) throw new InvalidOperationException("设备已离线");
        object policy = new PolicyConfig();
        try
        {
            // Compatibility interface, not a documented stable Windows API. Do not alter communications role.
            var api = (IPolicy)policy;
            Marshal.ThrowExceptionForHR(api.SetDefaultEndpoint(id, 0));
            Marshal.ThrowExceptionForHR(api.SetDefaultEndpoint(id, 1));
            if (!Read(flow).Devices.Any(d => d.Id == id && d.IsDefault)) throw new InvalidOperationException("默认设备回读未确认");
        }
        finally { Release(policy); }
    }
    /// <summary>Endpoint id of the default device for a role (0 console, 1 multimedia, 2 communications), or null.</summary>
    public static string? DefaultId(int flow, int role)
    {
        IDevices? en = null; IDevice? device = null;
        try { en = Enumerator(); if (en.GetDefaultAudioEndpoint(flow, role, out device) != 0) return null; device.GetId(out var id); return id; }
        catch (COMException) { return null; }
        finally { Release(device); Release(en); }
    }
    /// <summary>Makes <paramref name="id"/> the default communications device only; console and multimedia roles are untouched.</summary>
    public static void SetCommunications(string id)
    {
        object policy = new PolicyConfig();
        try { Marshal.ThrowExceptionForHR(((IPolicy)policy).SetDefaultEndpoint(id, 2)); }
        finally { Release(policy); }
    }
    /// <summary>Subscribes to endpoint notifications; dispose to unsubscribe.</summary>
    internal static IDisposable Watch(INotificationClient client)
    {
        var en = Enumerator();
        Marshal.ThrowExceptionForHR(en.RegisterEndpointNotificationCallback(client));
        return new Subscription(en, client);
    }
    sealed class Subscription(IDevices en, INotificationClient client) : IDisposable
    {
        bool done;
        public void Dispose() { if (done) return; done = true; try { en.UnregisterEndpointNotificationCallback(client); } catch (COMException) { } Release(en); }
    }
    [DllImport("ole32.dll")] static extern int PropVariantClear(ref PropVariant value);
    [StructLayout(LayoutKind.Sequential)] internal struct PropertyKey { public Guid Format; public uint Id; }
    [StructLayout(LayoutKind.Explicit, Size = 24)] struct PropVariant { [FieldOffset(0)] public ushort Type; [FieldOffset(8)] public IntPtr Pointer; }
    [ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class DeviceEnumerator { }
    [ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface IDevices
    {
        [PreserveSig] int EnumAudioEndpoints(int flow, uint mask, out ICollection devices);
        [PreserveSig] int GetDefaultAudioEndpoint(int flow, int role, out IDevice device);
        [PreserveSig] int GetDevice([MarshalAs(UnmanagedType.LPWStr)] string id, out IDevice device);
        [PreserveSig] int RegisterEndpointNotificationCallback(INotificationClient client);
        [PreserveSig] int UnregisterEndpointNotificationCallback(INotificationClient client);
    }
    /// <summary>IMMNotificationClient. Callbacks arrive on an audio-service thread and must return quickly.</summary>
    [ComImport, Guid("7991EEC9-7E89-4D85-8390-6C703CEC60C0"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] internal interface INotificationClient
    {
        [PreserveSig] int OnDeviceStateChanged([MarshalAs(UnmanagedType.LPWStr)] string id, uint state);
        [PreserveSig] int OnDeviceAdded([MarshalAs(UnmanagedType.LPWStr)] string id);
        [PreserveSig] int OnDeviceRemoved([MarshalAs(UnmanagedType.LPWStr)] string id);
        [PreserveSig] int OnDefaultDeviceChanged(int flow, int role, [MarshalAs(UnmanagedType.LPWStr)] string? id);
        [PreserveSig] int OnPropertyValueChanged([MarshalAs(UnmanagedType.LPWStr)] string id, PropertyKey key);
    }
    [ComImport, Guid("0BD7A1BE-7A1A-44DB-8397-CC5392387B5E"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface ICollection
    { [PreserveSig] int GetCount(out uint count); [PreserveSig] int Item(uint index, out IDevice device); }
    [ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface IDevice
    {
        [PreserveSig] int Activate(ref Guid id, uint context, IntPtr activation, [MarshalAs(UnmanagedType.IUnknown)] out object result);
        [PreserveSig] int OpenPropertyStore(uint access, out IProperties properties);
        [PreserveSig] int GetId([MarshalAs(UnmanagedType.LPWStr)] out string id);
    }
    [ComImport, Guid("886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface IProperties
    { [PreserveSig] int GetCount(out uint count); [PreserveSig] int GetAt(uint index, out PropertyKey key); [PreserveSig] int GetValue(ref PropertyKey key, out PropVariant value); }
    [ComImport, Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface IVolume
    {
        [PreserveSig] int RegisterControlChangeNotify(IntPtr callback);
        [PreserveSig] int UnregisterControlChangeNotify(IntPtr callback);
        [PreserveSig] int GetChannelCount(out uint count);
        [PreserveSig] int SetMasterVolumeLevel(float value, ref Guid context);
        [PreserveSig] int SetMasterVolumeLevelScalar(float value, ref Guid context);
        [PreserveSig] int GetMasterVolumeLevel(out float value);
        [PreserveSig] int GetMasterVolumeLevelScalar(out float value);
        [PreserveSig] int SetChannelVolumeLevel(uint channel, float value, ref Guid context);
        [PreserveSig] int SetChannelVolumeLevelScalar(uint channel, float value, ref Guid context);
        [PreserveSig] int GetChannelVolumeLevel(uint channel, out float value);
        [PreserveSig] int GetChannelVolumeLevelScalar(uint channel, out float value);
        [PreserveSig] int SetMute([MarshalAs(UnmanagedType.Bool)] bool mute, ref Guid context);
        [PreserveSig] int GetMute([MarshalAs(UnmanagedType.Bool)] out bool mute);
    }
    [ComImport, Guid("870AF99C-171D-4F9E-AF0D-E63DF40C2BC9")] class PolicyConfig { }
    [ComImport, Guid("F8679F50-850A-41CF-9C72-430F290290C8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface IPolicy
    {
        void Reserved1(); void Reserved2(); void Reserved3(); void Reserved4(); void Reserved5();
        void Reserved6(); void Reserved7(); void Reserved8(); void Reserved9(); void Reserved10();
        [PreserveSig] int SetDefaultEndpoint([MarshalAs(UnmanagedType.LPWStr)] string id, int role);
    }
}

