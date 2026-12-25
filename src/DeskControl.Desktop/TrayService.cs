using System.Windows;

namespace DeskControl;
sealed class TrayService : IDisposable
{
    readonly System.Windows.Forms.NotifyIcon icon;
    readonly HostClient client;
    FlyoutWindow? flyout;
    public TrayService(HostClient client)
    {
        this.client = client;
        icon = new System.Windows.Forms.NotifyIcon
        {
            Text = "Desk Control",
            Icon = System.Drawing.SystemIcons.Application,
            Visible = true
        };
        var menu = new System.Windows.Forms.ContextMenuStrip();
        menu.Items.Add("打开控制面", null, (_, _) => Application.Current.Dispatcher.Invoke(() => App.ShowControl(client)));
        menu.Items.Add("打开工作室", null, (_, _) => Application.Current.Dispatcher.Invoke(() => App.ShowStudio(client)));
        menu.Items.Add(new System.Windows.Forms.ToolStripSeparator());
        menu.Items.Add("退出应用与后台", null, (_, _) => Application.Current.Dispatcher.Invoke(() => App.ExitApp(client)));
        icon.ContextMenuStrip = menu;
        icon.MouseClick += (_, e) =>
        {
            if (e.Button != System.Windows.Forms.MouseButtons.Left) return;
            Application.Current.Dispatcher.Invoke(ToggleFlyout);
        };
    }
    void ToggleFlyout()
    {
        if (flyout is { IsVisible: true }) { flyout.Hide(); return; }
        flyout ??= new FlyoutWindow(client);
        flyout.ShowNearTray();
    }
    public void Dispose()
    {
        icon.Visible = false;
        icon.Dispose();
        flyout?.ForceClose();
    }
}
