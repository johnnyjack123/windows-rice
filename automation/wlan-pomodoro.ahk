; rice: start a pomodoro when this computer arrives on one of the Wi-Fi
; networks below. rice only carries out the action (`rice.exe --action
; pomodoro.start`); when to do it is decided here. Setup: docs/AUTOMATION.md.
;
; "Arrives" means: connected to a listed network that was not seen for a
; while (AWAY_MINUTES) - when the script starts, after coming to the office,
; after a long sleep. A short Wi-Fi hiccup does not restart a pomodoro you
; stopped yourself, and a pomodoro in progress is never touched.

#Requires AutoHotkey v2.0
#SingleInstance Force
Persistent

; ── Settings ────────────────────────────────────────────────────────────

; Names (SSIDs) of the networks, exactly as Windows shows them (case matters).
WIFI_NAMES := ["My Office Wi-Fi", "Library"]

; A listed network counts as new again after this many minutes without it.
AWAY_MINUTES := 10

; Path to rice.exe; empty = the rice that is running.
RICE_EXE := ""

; How often to look, in seconds.
CHECK_SECONDS := 10

; ────────────────────────────────────────────────────────────────────────

; Unloading wlanapi.dll (DllCall does that after every call) would end the
; WLAN client handle, so it stays loaded.
DllCall("LoadLibrary", "Str", "wlanapi.dll", "Ptr")

A_IconTip := "rice: pomodoro on Wi-Fi"
lastSeen := 0       ; A_TickCount when a listed network was last connected
dueSince := 0       ; A_TickCount when a start became due (0 = none)
warned := false     ; the location hint was shown

SetTimer(Check, CHECK_SECONDS * 1000)
Check()

Check() {
    global lastSeen, dueSince
    if !OnListedWifi() {
        dueSince := 0
        return
    }
    if !lastSeen || A_TickCount - lastSeen > AWAY_MINUTES * 60000
        dueSince := A_TickCount
    lastSeen := A_TickCount
    if dueSince
        TryStart()
}

; Asks rice to start; tries again on the next look while rice is not running
; or still starting (e.g. right after logging in), for at most three minutes.
TryStart() {
    global dueSince
    if A_TickCount - dueSince > 3 * 60000 {
        dueSince := 0
        return
    }
    exe := RiceExe()
    if exe = ""
        return
    ; 0 = started or already in progress, 1 = rice not ready, 2 = unknown action
    if RunWait('"' exe '" --action pomodoro.start', , "Hide") != 1
        dueSince := 0
}

RiceExe() {
    if RICE_EXE != ""
        return RICE_EXE
    try return ProcessGetPath("rice.exe")
    return ""
}

OnListedWifi() {
    for ssid in ConnectedSsids() {
        for name in WIFI_NAMES {
            if ssid == name
                return true
        }
    }
    return false
}

; SSIDs of all connected Wi-Fi adapters (Native Wifi API).
ConnectedSsids() {
    global warned
    ssids := []
    version := 0, client := 0
    if DllCall("wlanapi\WlanOpenHandle", "UInt", 2, "Ptr", 0, "UInt*", &version, "Ptr*", &client, "UInt")
        return ssids
    list := 0
    if !DllCall("wlanapi\WlanEnumInterfaces", "Ptr", client, "Ptr", 0, "Ptr*", &list, "UInt") {
        ; WLAN_INTERFACE_INFO_LIST: two DWORDs, then 532-byte entries
        ; (GUID, description WCHAR[256], state at offset 528; 1 = connected).
        loop NumGet(list, 0, "UInt") {
            item := list + 8 + (A_Index - 1) * 532
            if NumGet(item, 528, "UInt") != 1
                continue
            size := 0, data := 0
            ; 7 = wlan_intf_opcode_current_connection
            error := DllCall("wlanapi\WlanQueryInterface", "Ptr", client, "Ptr", item, "UInt", 7, "Ptr", 0
                , "UInt*", &size, "Ptr*", &data, "Ptr", 0, "UInt")
            if error = 5 && !warned {
                warned := true
                TrayTip("Windows hides the Wi-Fi name. Allow desktop apps to use your location:"
                    . " Settings > Privacy & security > Location.", "rice: pomodoro on Wi-Fi")
            }
            if error
                continue
            ; WLAN_CONNECTION_ATTRIBUTES: the SSID length (ULONG) sits at 520,
            ; its bytes (UTF-8, not terminated) at 524.
            length := Min(NumGet(data, 520, "UInt"), 32)
            bytes := Buffer(length + 1, 0)
            DllCall("RtlMoveMemory", "Ptr", bytes, "Ptr", data + 524, "UPtr", length)
            ssids.Push(StrGet(bytes, "UTF-8"))
            DllCall("wlanapi\WlanFreeMemory", "Ptr", data)
        }
        DllCall("wlanapi\WlanFreeMemory", "Ptr", list)
    }
    DllCall("wlanapi\WlanCloseHandle", "Ptr", client, "Ptr", 0)
    return ssids
}
