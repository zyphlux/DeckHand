# Verify the public endpoint from .NET independently of the Rust naming code.
$ErrorActionPreference = 'Stop'
$sid = [Security.Principal.WindowsIdentity]::GetCurrent().User
$sha = [Security.Cryptography.SHA256]::Create()
function Get-SidPrefix([string]$value) {
    $hash = $sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($value))
    [BitConverter]::ToString($hash).Replace('-', '').Substring(0, 16)
}
$name = "DeckHand.M3.$(Get-SidPrefix $sid.Value).$([Diagnostics.Process]::GetCurrentProcess().SessionId)$env:DECKHAND_TEST_INSTANCE"
$mutex = [Threading.Mutex]::OpenExisting("Local\$name")
if ($mutex.WaitOne(0)) { throw 'Host mutex is unowned' }
$pipe = [IO.Pipes.NamedPipeClientStream]::new('.', $name, 'InOut', 'Asynchronous')
try {
    $pipe.Connect(2000)
    $acl = $pipe.GetAccessControl()
    $rules = $acl.GetAccessRules($true, $true, [Security.Principal.SecurityIdentifier])
    if ($acl.GetOwner([Security.Principal.SecurityIdentifier]) -ne $sid -or
        $rules.Count -ne 1 -or $rules[0].IdentityReference -ne $sid -or
        $rules[0].AccessControlType -ne 'Allow') { throw 'Unexpected pipe security' }
    $id = [Guid]::NewGuid().ToString()
    $body = [Text.Encoding]::UTF8.GetBytes((@{Id=$id; Type='state.get'; Version=1} | ConvertTo-Json -Compress))
    $writer = [IO.BinaryWriter]::new($pipe)
    $writer.Write([int]$body.Length)
    $writer.Write($body)
    $writer.Flush()
    $reader = [IO.BinaryReader]::new($pipe)
    $reply = [Text.Encoding]::UTF8.GetString($reader.ReadBytes($reader.ReadInt32())) | ConvertFrom-Json
    if ($reply.Id -ne $id -or $reply.State.Devices.Audio.Devices[0].Id -ne 'demo-audio') { throw 'Unexpected state' }
} finally {
    $pipe.Dispose()
    $mutex.Dispose()
    $sha.Dispose()
}
