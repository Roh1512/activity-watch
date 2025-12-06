import json
import os
import logging
from typing import List, Any
from pathlib import Path

from aw_core.config import load_config_toml
from aw_core.dirs import get_data_dir

logger = logging.getLogger(__name__)

default_config = """
[aw-qt]
autostart_modules = ["aw-server", "aw-watcher-afk", "aw-watcher-window"]

[aw-qt-testing]
autostart_modules = ["aw-server", "aw-watcher-afk", "aw-watcher-window"]
""".strip()


def get_tracking_state_path(testing: bool) -> Path:
    """Get the path to the tracking state file"""
    data_dir = get_data_dir("aw-qt")
    filename = "tracking_state.json" if not testing else "tracking_state_testing.json"
    return Path(data_dir) / filename


def load_tracking_state(testing: bool) -> bool:
    """
    Load tracking enabled/disabled state from file.
    Returns True if tracking is enabled, False if disabled (default).
    
    IMPORTANT: Tracking is DISABLED by default. It will only be enabled
    when the user explicitly enables it via the tray icon menu.
    This ensures no tracking occurs without user consent.
    """
    state_path = get_tracking_state_path(testing)
    if not state_path.exists():
        # Default to disabled - tracking should never start automatically
        return False
    
    try:
        with open(state_path, 'r') as f:
            data = json.load(f)
            return data.get("tracking_enabled", False)
    except Exception as e:
        logger.warning(f"Failed to load tracking state: {e}")
        return False  # Default to disabled


def save_tracking_state(testing: bool, enabled: bool) -> None:
    """Save tracking enabled/disabled state to file"""
    state_path = get_tracking_state_path(testing)
    state_path.parent.mkdir(parents=True, exist_ok=True)
    
    try:
        with open(state_path, 'w') as f:
            json.dump({"tracking_enabled": enabled}, f)
        logger.info(f"Tracking state saved: enabled={enabled}")
    except Exception as e:
        logger.error(f"Failed to save tracking state: {e}")


class AwQtSettings:
    def __init__(self, testing: bool):
        """
        An instance of loaded settings, containing a list of modules to autostart.
        Constructor takes a `testing` boolean as an argument
        """
        config = load_config_toml("aw-qt", default_config)
        config_section: Any = config["aw-qt" if not testing else "aw-qt-testing"]

        self.autostart_modules: List[str] = config_section["autostart_modules"]
