<#
.SYNOPSIS
  Registers (-Install) or removes (-Uninstall) rice's package identity.
  Run by the installer from <install dir>\identity (src-tauri\windows\hooks.nsh).

.DESCRIPTION
  -Install trusts rice's signing certificate for package installs and
  registers the signed sparse package with the install folder as its
  external location. Windows' installation service only accepts
  certificates of the machine store (Cert:\LocalMachine\TrustedPeople), so
  that single step runs elevated: one UAC prompt, and only if the
  certificate is not trusted yet. Every CI build signs with a certificate of
  its own, so the same step removes the ones earlier rice builds left there
  (but never one whose private key lives in this user's store: that is the
  certificate of the user's own local builds). -Uninstall removes package and
  certificate again (UAC once more for the machine store).
  A failure or a declined prompt leaves rice working without
  notifications; it never stops the installer.
#>
param(
  [switch]$Install,
  [switch]$Uninstall
)

$ErrorActionPreference = 'Stop'
$name = 'io.github.johnnyjack123.rice'
$installDir = Split-Path -Parent $PSScriptRoot
$cer = Join-Path $PSScriptRoot 'rice.cer'
$msix = Join-Path $PSScriptRoot 'rice.msix'
$thumbprint = (New-Object System.Security.Cryptography.X509Certificates.X509Certificate2 $cer).Thumbprint
$machineCert = "Cert:\LocalMachine\TrustedPeople\$thumbprint"

# Runs one PowerShell command elevated (UAC) and waits for it.
function Invoke-Elevated([string]$command) {
  $encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($command))
  $shell = Join-Path $PSHOME 'powershell.exe'
  Start-Process -FilePath $shell -Verb RunAs -Wait -WindowStyle Hidden `
    -ArgumentList '-NoLogo', '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-EncodedCommand', $encoded
}

# Earlier installers trusted the certificate for the user only, which Windows ignores.
# The user's view of a store also lists the machine's certificates, and deleting
# that one needs an administrator: the error used to stop this script right after
# it had removed the package, so every update lost the identity. Only a copy that
# really lives in the user's store is removed, and a failure never stops us.
if (Test-Path "HKCU:\Software\Microsoft\SystemCertificates\TrustedPeople\Certificates\$thumbprint") {
  try {
    Remove-Item -LiteralPath "Cert:\CurrentUser\TrustedPeople\$thumbprint" -ErrorAction Stop
  } catch {
    Write-Warning "Could not remove the per-user certificate: $_"
  }
}

# Updates and repairs start from scratch (the same version cannot be added twice).
Get-AppxPackage -Name $name | ForEach-Object { Remove-AppxPackage -Package $_.PackageFullName }

if ($Uninstall) {
  if (Test-Path $machineCert) {
    try {
      Invoke-Elevated "Remove-Item -LiteralPath '$machineCert'"
    } catch {
      Write-Warning "The certificate stays trusted (UAC declined): $_"
    }
  }
  return
}

if ($Install) {
  if (-not (Test-Path $machineCert)) {
    $path = $cer.Replace("'", "''")
    $command = "Import-Certificate -FilePath '$path' -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null"
    # Certificates of earlier rice builds; the package is re-signed right below, so none of them is needed any more.
    $stale = Get-ChildItem Cert:\LocalMachine\TrustedPeople |
      Where-Object { $_.Subject -eq 'CN=rice' -and $_.Thumbprint -ne $thumbprint -and -not (Test-Path "Cert:\CurrentUser\My\$($_.Thumbprint)") } |
      Select-Object -First 50
    foreach ($old in $stale) {
      # Thumbprints are hex digits only, so they are safe inside the command.
      $command += "; Remove-Item -LiteralPath 'Cert:\LocalMachine\TrustedPeople\$($old.Thumbprint)' -ErrorAction SilentlyContinue"
    }
    try {
      Invoke-Elevated $command
    } catch {
      throw "The certificate was not trusted (UAC declined?): $_ - rice runs without notifications."
    }
  }
  if (-not (Test-Path $machineCert)) {
    throw 'The certificate was not trusted; rice runs without notifications.'
  }
  Add-AppxPackage -Path $msix -ExternalLocation $installDir
}
