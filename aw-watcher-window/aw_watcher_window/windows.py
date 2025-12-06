import logging
import os
import time
from typing import Optional

import win32api
import win32gui
import win32process
import wmi

logger = logging.getLogger(__name__)


def get_app_path(hwnd) -> Optional[str]:
    """Get application path given hwnd."""
    path = None

    _, pid = win32process.GetWindowThreadProcessId(hwnd)
    
    # Skip invalid PIDs (0 is the system idle process, can't be opened)
    if pid == 0:
        return None
    
    try:
        process = win32api.OpenProcess(
            0x0400 | 0x0010, False, pid
        )  # PROCESS_QUERY_INFORMATION | PROCESS_VM_READ
    except Exception as e:
        logger.debug(f"Could not open process {pid}: {e}")
        return None

    try:
        path = win32process.GetModuleFileNameEx(process, 0)
    except Exception as e:
        logger.debug(f"Could not get module filename for process {pid}: {e}")
    finally:
        try:
            win32api.CloseHandle(process)
        except Exception:
            pass

    return path


def get_app_name(hwnd) -> Optional[str]:
    """Get application filename given hwnd."""
    path = get_app_path(hwnd)

    if path is None:
        return None

    return os.path.basename(path)


def get_window_title(hwnd):
    return win32gui.GetWindowText(hwnd)


def get_active_window_handle():
    hwnd = win32gui.GetForegroundWindow()
    return hwnd


# WMI-version, used as fallback if win32gui/win32process/win32api fails (such as for "run as admin" processes)

_wmi_connection = None

def get_wmi_connection():
    """Get or create WMI connection (lazy initialization)."""
    global _wmi_connection
    if _wmi_connection is None:
        _wmi_connection = wmi.WMI()
    return _wmi_connection

"""
Much of this derived from: http://stackoverflow.com/a/14973422/965332
"""


def get_app_name_wmi(hwnd) -> Optional[str]:
    """Get application filename given hwnd."""
    name = None
    _, pid = win32process.GetWindowThreadProcessId(hwnd)
    
    # Skip invalid PIDs
    if pid == 0:
        return None
    
    try:
        c = get_wmi_connection()
        for p in c.query("SELECT Name FROM Win32_Process WHERE ProcessId = %s" % str(pid)):
            name = p.Name
            break
    except Exception as e:
        logger.debug(f"WMI query failed for process {pid}: {e}")
        return None
        
    return name


def get_app_path_wmi(hwnd) -> Optional[str]:
    """Get application path given hwnd."""
    path = None

    _, pid = win32process.GetWindowThreadProcessId(hwnd)
    
    # Skip invalid PIDs
    if pid == 0:
        return None
    
    try:
        c = get_wmi_connection()
        for p in c.query(
            "SELECT ExecutablePath FROM Win32_Process WHERE ProcessId = %s" % str(pid)
        ):
            path = p.ExecutablePath
            break
    except Exception as e:
        logger.debug(f"WMI query failed for process {pid}: {e}")
        return None

    return path


if __name__ == "__main__":
    while True:
        hwnd = get_active_window_handle()
        print("Title:", get_window_title(hwnd))
        print("App:        ", get_app_name(hwnd))
        print("App (wmi):  ", get_app_name_wmi(hwnd))
        print("Path:       ", get_app_path(hwnd))
        print("Path (wmi): ", get_app_path_wmi(hwnd))

        time.sleep(1.0)
