using Windows.Devices.Enumeration;
using Windows.Media.Audio;

namespace DeskControl;
public sealed class BluetoothAudio : IDisposable
{
    AudioPlaybackConnection? connection;
    string? deviceId;
    public string? ConnectedDeviceId => connection?.State == AudioPlaybackConnectionState.Opened ? deviceId : null;
    public event Action<string>? StatusChanged;
    public static async Task<List<BluetoothItem>> Read()
    {
        var devices = await DeviceInformation.FindAllAsync(AudioPlaybackConnection.GetDeviceSelector());
        return devices.Select(d => new BluetoothItem(d.Id, d.Name)).ToList();
    }
    public async Task Connect(string id)
    {
        Dispose();
        connection = AudioPlaybackConnection.TryCreateFromId(id) ?? throw new InvalidOperationException("无法为该设备建立音频接收");
        deviceId=id;
        try
        {
            connection.StateChanged += OnStateChanged;
            await connection.StartAsync();
            var result = await connection.OpenAsync();
            if (result.Status != AudioPlaybackConnectionOpenResultStatus.Success) throw new InvalidOperationException("蓝牙音频连接失败：" + result.Status);
            StatusChanged?.Invoke("蓝牙音频已建立");
        }
        catch { Dispose(); throw; }
    }
    void OnStateChanged(AudioPlaybackConnection sender, object args) => StatusChanged?.Invoke(sender.State == AudioPlaybackConnectionState.Opened ? "蓝牙音频已建立" : "蓝牙音频已断开");
    public void Dispose()
    {
        deviceId=null;
        if (connection == null) return;
        connection.StateChanged -= OnStateChanged;
        connection.Dispose(); connection = null;
    }
}

