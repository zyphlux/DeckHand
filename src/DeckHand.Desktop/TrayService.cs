using System.Windows;
using Forms = System.Windows.Forms;
using Drawing = System.Drawing;

namespace DeckHand;
sealed class TrayService : IDisposable
{
    readonly Forms.NotifyIcon icon;
    readonly HostClient client;
    readonly IntPtr iconHandle;
    FlyoutWindow? flyout;
    public TrayService(HostClient client)
    {
        this.client = client;
        var (brand, handle) = Theme.CreateTrayIcon();
        iconHandle = handle;
        icon = new Forms.NotifyIcon { Text = "DeckHand", Icon = brand, Visible = true };
        var menu = new Forms.ContextMenuStrip
        {
            Renderer = new DarkMenuRenderer(), ShowImageMargin = false, Padding = new Forms.Padding(4),
            BackColor = Ink(Theme.Surface), ForeColor = Ink(Theme.Text), Font = new Drawing.Font("Segoe UI", 9.5f)
        };
        menu.Items.Add("打开控制面", null, (_, _) => Application.Current.Dispatcher.Invoke(() => App.ShowControl(client)));
        menu.Items.Add("打开工作室", null, (_, _) => Application.Current.Dispatcher.Invoke(() => App.ShowStudio(client)));
        menu.Items.Add(new Forms.ToolStripSeparator());
        menu.Items.Add("退出应用与后台", null, (_, _) => Application.Current.Dispatcher.Invoke(() => App.ExitApp(client)));
        foreach (Forms.ToolStripItem item in menu.Items) { item.ForeColor = Ink(Theme.Text); item.Padding = new Forms.Padding(6, 5, 18, 5); }
        icon.ContextMenuStrip = menu;
        icon.MouseClick += (_, e) =>
        {
            if (e.Button != Forms.MouseButtons.Left) return;
            Application.Current.Dispatcher.Invoke(ToggleFlyout);
        };
    }
    static Drawing.Color Ink(string hex) { var c = Theme.ColorOf(hex); return Drawing.Color.FromArgb(c.A, c.R, c.G, c.B); }
    void ToggleFlyout()
    {
        if (flyout is { IsVisible: true }) { flyout.Hide(); return; }
        flyout ??= new FlyoutWindow(client);
        flyout.ShowNearTray();
    }
    public void Dispose()
    {
        icon.Visible = false;
        icon.Icon?.Dispose();
        icon.Dispose();
        Theme.DestroyIcon(iconHandle);
        flyout?.ForceClose();
    }

    /// <summary>Paints the WinForms tray menu in the app's dark palette.</summary>
    sealed class DarkMenuRenderer() : Forms.ToolStripProfessionalRenderer(new Palette())
    {
        protected override void OnRenderItemText(Forms.ToolStripItemTextRenderEventArgs e) { e.TextColor = Ink(Theme.Text); base.OnRenderItemText(e); }
        protected override void OnRenderSeparator(Forms.ToolStripSeparatorRenderEventArgs e)
        {
            using var pen = new Drawing.Pen(Ink(Theme.Line));
            int y = e.Item.Height / 2; e.Graphics.DrawLine(pen, 8, y, e.Item.Width - 8, y);
        }
    }
    sealed class Palette : Forms.ProfessionalColorTable
    {
        public override Drawing.Color ToolStripDropDownBackground => Ink(Theme.Surface);
        public override Drawing.Color MenuBorder => Ink(Theme.LineStrong);
        public override Drawing.Color MenuItemBorder => Ink(Theme.LineStrong);
        public override Drawing.Color MenuItemSelected => Ink(Theme.Hover);
        public override Drawing.Color MenuItemSelectedGradientBegin => Ink(Theme.Hover);
        public override Drawing.Color MenuItemSelectedGradientEnd => Ink(Theme.Hover);
        public override Drawing.Color ImageMarginGradientBegin => Ink(Theme.Surface);
        public override Drawing.Color ImageMarginGradientMiddle => Ink(Theme.Surface);
        public override Drawing.Color ImageMarginGradientEnd => Ink(Theme.Surface);
        public override Drawing.Color SeparatorDark => Ink(Theme.Line);
        public override Drawing.Color SeparatorLight => Ink(Theme.Line);
    }
}
