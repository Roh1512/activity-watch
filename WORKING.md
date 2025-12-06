# ActivityWatch - Comprehensive Architecture and Component Analysis

## Table of Contents

1. [Overview](#overview)
2. [High-Level Architecture](#high-level-architecture)
3. [Core Components](#core-components)
4. [Data Flow and Communication](#data-flow-and-communication)
5. [Technical Implementation Details](#technical-implementation-details)
6. [Component Integration](#component-integration)
7. [Extension Ecosystem](#extension-ecosystem)

---

## Overview

**ActivityWatch** is a free, open-source, privacy-focused automated time tracker that records user activities on their computer without compromising privacy. All data stays on the user's local machine, giving users complete control over their information.

### Key Characteristics

- **Privacy-First**: All data stored locally, user owns their data
- **Cross-Platform**: Supports Windows, macOS, Linux, and Android
- **Extensible**: Modular architecture with watcher plugins
- **Open Source**: MPL-2.0 licensed

### Primary Capabilities

- Tracks active application and window titles
- Monitors keyboard/mouse activity (AFK detection)
- Records browser tab activity via extensions
- Supports editor plugins for coding activity
- Provides data visualization and analysis via web UI
- Offers query language for data transformation

---

## High-Level Architecture

ActivityWatch follows a **client-server architecture** with multiple independent components communicating via REST API:

```
┌─────────────────────────────────────────────────────────────┐
│                        User Interface Layer                  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │   aw-qt      │  │  aw-webui    │  │  aw-notify   │      │
│  │  (Tray Icon) │  │  (Vue.js UI) │  │(Notifications)│      │
│  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘      │
└─────────┼──────────────────┼──────────────────┼─────────────┘
          │                  │                  │
          │     HTTP REST API (localhost:5600 or 5666)
          │                  │                  │
┌─────────┴──────────────────┴──────────────────┴─────────────┐
│                      Server Layer                            │
│  ┌────────────────────────────────────────────────────┐     │
│  │  aw-server (Python) or aw-server-rust             │     │
│  │  - REST API Endpoints                              │     │
│  │  - Query Engine                                    │     │
│  │  - Datastore Management                            │     │
│  └────────────────────┬───────────────────────────────┘     │
└───────────────────────┼─────────────────────────────────────┘
                        │
┌───────────────────────┼─────────────────────────────────────┐
│                 Data Collection Layer                        │
│  ┌────────────────┐ ┌──────────────┐ ┌──────────────┐      │
│  │ aw-watcher-    │ │ aw-watcher-  │ │ aw-watcher-  │      │
│  │   window       │ │    afk       │ │    web       │      │
│  └────────┬───────┘ └──────┬───────┘ └──────┬───────┘      │
└───────────┼─────────────────┼─────────────────┼─────────────┘
            │                 │                 │
            ▼                 ▼                 ▼
    ┌─────────────────────────────────────────────┐
    │        System/Browser Events                │
    │  (Window Changes, Input Events, Tabs)       │
    └─────────────────────────────────────────────┘
```

---

## Core Components

### 1. aw-server (Python) / aw-server-rust

**Purpose**: Central data repository and API server

**Key Responsibilities**:

- Expose REST API for data management
- Store time-series event data in buckets
- Execute data transformation queries
- Serve the web UI
- Handle bucket CRUD operations
- Process heartbeat signals from watchers

**Implementation Details**:

**Python Version** (`aw-server`):

- Built with Flask/Werkzeug
- Uses Peewee ORM with SQLite backend
- Default port: 5600 (production), 5666 (testing)
- Located in: `aw-server/aw_server/`

**Rust Version** (`aw-server-rust`):

- Built with Rocket web framework
- Native Rust datastore implementation
- Planned future default (better performance)
- Located in: `aw-server-rust/aw-server/`

**API Endpoints**:

```
/api/0/buckets                    # List/create buckets
/api/0/buckets/{id}/events        # CRUD operations on events
/api/0/buckets/{id}/heartbeat     # Heartbeat endpoint
/api/0/query                      # Query execution
/api/0/export                     # Data export
/api/0/import                     # Data import
/api/0/info                       # Server information
/api/0/settings                   # Server settings
```

**Key Files**:

- `aw-server/aw_server/main.py` - Entry point and configuration
- `aw-server/aw_server/api.py` - Core API logic
- `aw-server/aw_server/server.py` - Server initialization
- `aw-server/aw_server/rest.py` - REST endpoint handlers

---

### 2. aw-core

**Purpose**: Core library providing fundamental data structures and utilities

**Key Components**:

**Models** (`aw_core/models.py`):

```python
class Event:
    - id: Optional[Id]
    - timestamp: datetime
    - duration: timedelta
    - data: Dict[str, Any]
```

**Datastore** (`aw_datastore/`):

- Abstract storage interface
- Multiple storage backends (SQLite, Memory, MongoDB-compatible)
- Event persistence and retrieval
- Bucket management

**Transform** (`aw_transform/`):

- Event transformation functions
- Heartbeat merging
- Event filtering and classification
- Data aggregation utilities

**Query Engine** (`aw_query/`):

- Custom query language parser
- Query execution engine
- Functions for data transformation:
  - `filter_keyvals()` - Filter events by key-value pairs
  - `merge_events_by_keys()` - Merge similar events
  - `chunk_events_by_key()` - Group events
  - `sort_by_duration()` - Sort by time spent
  - `flood()` - Fill time periods

**Key Files**:

- `aw-core/aw_core/models.py` - Data models
- `aw-core/aw_datastore/datastore.py` - Storage abstraction
- `aw-core/aw_query/query2.py` - Query engine
- `aw-core/aw_transform/` - Transformation functions

---

### 3. aw-client

**Purpose**: Client library for interacting with aw-server

**Key Features**:

**ActivityWatchClient Class**:

```python
client = ActivityWatchClient(
    client_name="my-watcher",
    testing=False,
    host="localhost",
    port=5600
)
```

**Main Methods**:

- `create_bucket()` - Create data buckets
- `heartbeat()` - Send heartbeat signals
- `insert_event()` - Insert individual events
- `get_events()` - Retrieve events
- `query()` - Execute queries

**Request Queue System**:

- Asynchronous request handling
- Persistent queue (survives crashes)
- Automatic retry on connection failure
- Pre-merge heartbeats to reduce traffic
- File-based persistence using SQLite

**Key Files**:

- `aw-client/aw_client/client.py` - Main client implementation
- `aw-client/aw_client/singleinstance.py` - Prevent duplicate instances

---

### 4. aw-watcher-window

**Purpose**: Track currently active window and application

**Functionality**:

- Polls active window information periodically (default: 1 second)
- Captures window title and application name
- Platform-specific implementations:
  - **Windows**: Win32 API (`windows.py`)
  - **macOS**: Swift/JXA/AppleScript (`macos.py`, `macos.swift`)
  - **Linux**: X11/xprop (`xlib.py`, `xprop.py`)

**Data Structure**:

```python
{
    "app": "Google Chrome",
    "title": "ActivityWatch Documentation"
}
```

**Heartbeat Pattern**:

- Sends heartbeat every poll interval
- Server merges consecutive identical events
- Pulsetime = poll_time + 1 second

**Key Files**:

- `aw-watcher-window/aw_watcher_window/main.py` - Main loop
- `aw-watcher-window/aw_watcher_window/lib.py` - Platform abstraction
- Platform-specific implementation files

---

### 5. aw-watcher-afk

**Purpose**: Detect user activity/inactivity (AFK = Away From Keyboard)

**Functionality**:

- Monitors keyboard and mouse input
- Tracks time since last input
- Reports AFK status based on timeout threshold
- Default timeout: 180 seconds (3 minutes)
- Default poll time: 5 seconds

**States**:

- `not-afk` - User is actively using computer
- `afk` - User has been inactive for timeout period

**Data Structure**:

```python
{
    "status": "not-afk"  # or "afk"
}
```

**Platform Implementation**:

- **Windows**: `GetLastInputInfo()` API
- **macOS**: `CGEventSourceSecondsSinceLastEventType()`
- **Linux**: X11 screensaver extension

**State Transitions**:

```
not-afk → [no input for timeout] → afk
afk → [input detected] → not-afk
```

**Key Files**:

- `aw-watcher-afk/aw_watcher_afk/afk.py` - Main watcher logic
- `aw-watcher-afk/aw_watcher_afk/listeners.py` - Input detection

---

### 6. aw-qt

**Purpose**: System tray application and module manager

**Responsibilities**:

- Provides system tray icon and menu
- Manages lifecycle of all ActivityWatch modules
- Auto-starts configured modules on boot
- Monitors module health (unexpected stops)
- Opens web UI in browser
- Displays module status

**Module Management**:

**Manager Class** (`manager.py`):

- Discovers bundled and system-installed modules
- Starts/stops modules as subprocesses
- Monitors module health
- Handles module auto-start preferences

**Discovery Process**:

1. Scan for `aw-*` executables in application directory
2. Scan system PATH for `aw-*` executables
3. Prioritize bundled over system modules
4. Filter out non-module files (aw-cli, aw-client, aw-qt itself)

**Module Lifecycle**:

```python
class Module:
    - name: str
    - path: Path
    - type: str  # "system" or "bundled"
    - started: bool
    - _process: subprocess.Popen

    def start(testing: bool)
    def stop()
    def is_alive() -> bool
```

**Auto-start Sequence**:

1. Start server first (aw-server-rust or aw-server)
2. Start remaining modules in parallel
3. Monitor for unexpected terminations

**Key Files**:

- `aw-qt/aw_qt/manager.py` - Module management
- `aw-qt/aw_qt/main.py` - Application entry point
- `aw-qt/aw_qt/trayicon.py` - System tray UI

---

### 7. aw-webui

**Purpose**: Web-based user interface for data visualization and analysis

**Technology Stack**:

- **Framework**: Vue.js 3 with Composition API
- **Build Tool**: Vite
- **Language**: TypeScript + JavaScript
- **Charts**: vis.js for timeline visualization
- **State Management**: Pinia stores

**Key Views**:

**Activity View** (`views/Activity.vue`):

- Daily activity summary
- Top applications by time
- Top window titles
- Top categories
- Timeline visualization
- Configurable date range

**Timeline View** (`views/Timeline.vue`):

- Interactive timeline of all events
- Zoom and pan capabilities
- Event details on hover
- Multiple bucket visualization

**Buckets View** (`views/Buckets.vue`):

- List all data buckets
- View bucket metadata
- Browse raw events
- Delete buckets

**Query Explorer** (`views/QueryExplorer.vue`):

- Interactive query editor
- Real-time query execution
- Result visualization
- Query debugging

**Settings View** (`views/Settings.vue`):

- Configure categories
- Manage server settings
- Data export/import

**Communication with Server**:

```typescript
// aw-webui creates AWClient instance
import { AWClient } from "aw-client";

const client = new AWClient("aw-webui", {
  testing: false,
  baseURL: "http://localhost:5600",
});
```

**Key Files**:

- `aw-server/aw-webui/src/main.js` - Application entry
- `aw-server/aw-webui/src/views/` - View components
- `aw-server/aw-webui/src/stores/` - State management
- `aw-server/aw-webui/src/util/awclient.ts` - Server communication

---

### 8. aw-notify

**Purpose**: Send desktop notifications based on activity patterns

**Features**:

- Time spent alerts (threshold-based)
- Daily/hourly check-ins
- Category tracking
- Goal achievement notifications
- Server availability monitoring

**Alert Types**:

**Threshold Alerts** (`CategoryAlert`):

```python
CategoryAlert(
    category="Work",
    thresholds=[15min, 30min, 1h, 2h, 4h],
    label="💼 Work",
    positive=True  # Positive reinforcement
)
```

**Scheduled Notifications**:

- **Hourly Check-in**: Summary every hour (when active)
- **Daily Summary**: End-of-day activity report
- **New Day**: Greeting on first activity of new day
- **Yesterday Summary**: Previous day's activity

**Notification Methods**:

1. **macOS**: terminal-notifier (preferred)
2. **All Platforms**: desktop-notifier library
3. Fallback to logging if all methods fail

**Query Integration**:

```python
# Uses canonicalEvents query to get activity data
query = """
{canonicalEvents}
duration = sum_durations(events);
cat_events = merge_events_by_keys(events, ["$category"]);
"""
result = aw_client.query(query, timeperiods)
```

**Key Files**:

- `aw-notify/aw_notify/main.py` - Main notification logic

---

## Data Flow and Communication

### Event Collection Flow

```
1. System Events (Window Change, Input, etc.)
           ↓
2. Watcher detects change
           ↓
3. Create Event object
   Event(timestamp=now, data={...}, duration=0)
           ↓
4. Send Heartbeat to server
   client.heartbeat(bucket_id, event, pulsetime)
           ↓
5. Client-side Pre-merge (optional, in queue)
   - Merge with last cached heartbeat if data matches
   - Only send when duration exceeds commit_interval
           ↓
6. HTTP POST to server
   POST /api/0/buckets/{id}/heartbeat?pulsetime=X
           ↓
7. Server-side Heartbeat Processing
   - Retrieve last event from bucket
   - If data matches and within pulsetime:
     * Merge: extend duration of last event
   - Else:
     * Insert as new event
           ↓
8. Store in Datastore (SQLite)
   - Bucket: events table
   - Indexed by timestamp
```

### Heartbeat Mechanism

**Purpose**: Efficiently track continuous states (active window, AFK status)

**How it Works**:

1. **Watcher sends heartbeats** at regular intervals (e.g., every 1 second)
2. **Each heartbeat has**:

   - `timestamp`: Current time
   - `duration`: 0 (initially)
   - `data`: Current state information
   - `pulsetime`: Maximum time gap for merging

3. **Server merges heartbeats**:

```python
def heartbeat_merge(last_event, heartbeat, pulsetime):
    if last_event.data == heartbeat.data:
        pulseperiod_end = last_event.timestamp + last_event.duration + pulsetime
        if last_event.timestamp <= heartbeat.timestamp <= pulseperiod_end:
            # Merge: extend duration
            new_duration = heartbeat.timestamp - last_event.timestamp
            last_event.duration = max(last_event.duration, new_duration)
            return last_event
    return None  # Don't merge, insert as new event
```

**Benefits**:

- Reduces database writes (merge instead of insert)
- Accurately captures duration of continuous states
- Tolerates brief network interruptions
- Handles out-of-order events gracefully

**Example**:

```
Time: 10:00:00 - Heartbeat: {app: "Chrome"} - Creates event
Time: 10:00:01 - Heartbeat: {app: "Chrome"} - Merges, duration=1s
Time: 10:00:02 - Heartbeat: {app: "Chrome"} - Merges, duration=2s
Time: 10:00:03 - Heartbeat: {app: "Firefox"} - New event
```

### Query Execution Flow

```
1. User submits query in Web UI
           ↓
2. POST /api/0/query
   Body: {
     query: ["bucket = find_bucket(...)", "RETURN = bucket"],
     timeperiods: ["2024-01-01T00:00:00Z/2024-01-02T00:00:00Z"]
   }
           ↓
3. Server parses query
   - Tokenize query string
   - Build abstract syntax tree (AST)
           ↓
4. Execute query for each timeperiod
   - Resolve variables
   - Call query functions
   - Access datastore for event retrieval
           ↓
5. Functions execute transformations
   - filter_keyvals()
   - merge_events_by_keys()
   - sort_by_duration()
   - etc.
           ↓
6. Return results as JSON
   [{result_for_period_1}, {result_for_period_2}, ...]
           ↓
7. Web UI visualizes results
```

### Data Storage Structure

**Buckets**: Logical containers for related events

```
Bucket Metadata:
- id: "aw-watcher-window_hostname"
- type: "currentwindow"
- client: "aw-watcher-window"
- hostname: "my-laptop"
- created: "2024-01-01T00:00:00Z"
```

**Events**: Time-series data points

```
Event Schema:
- id: 12345 (auto-increment)
- timestamp: "2024-01-01T10:00:00Z"
- duration: 120.5 (seconds)
- data: {"app": "Chrome", "title": "Documentation"}
```

**Storage Backend** (aw-server Python):

```
SQLite Database: ~/.local/share/activitywatch/aw-server/peewee-sqlite.v2.db

Tables:
- bucketmodel (bucket metadata)
- eventmodel (events for all buckets)

Indexes:
- timestamp (for time-range queries)
- bucket_id + timestamp (for efficient bucket queries)
```

---

## Technical Implementation Details

### Configuration System

**Config Files Location**:

- Linux: `~/.config/activitywatch/`
- macOS: `~/Library/Application Support/activitywatch/`
- Windows: `%LocalAppData%\activitywatch\`

**Config Structure** (TOML format):

```toml
[server]
host = "127.0.0.1"
port = 5600
storage = "peewee"
cors_origins = ""

[server-testing]
host = "127.0.0.1"
port = 5666
storage = "peewee"

[client]
commit_interval = 10.0  # seconds
```

### Module Communication

**All communication via REST API** (HTTP):

- Watchers → Server: POST events/heartbeats
- Web UI → Server: GET data, POST queries
- aw-notify → Server: GET events for analysis
- No direct inter-watcher communication

**Benefits**:

- Loose coupling between components
- Easy to develop/test components independently
- Language-agnostic (Python, Rust, JavaScript, etc.)
- Simple debugging with HTTP inspection tools

### Error Handling and Resilience

**Request Queue** (aw-client):

```python
class RequestQueue:
    - Persistent queue (SQLite-backed)
    - Automatic reconnection on failure
    - Request retry logic
    - Survives application crashes
    - Pre-merges heartbeats to reduce traffic
```

**Failure Scenarios**:

1. **Server Unavailable**:

   - Client queues requests to disk
   - Continues sending heartbeats to queue
   - Automatically reconnects when server available
   - Replays queued requests

2. **Watcher Crash**:

   - aw-qt detects unexpected termination
   - Can optionally restart watcher
   - Gap in data (duration of downtime)

3. **Database Corruption**:
   - SQLite WAL mode for crash recovery
   - Backup/export functionality in Web UI

### Platform-Specific Implementations

**Window Tracking**:

**Windows**:

```python
# Uses Win32 API
import win32gui, win32process
hwnd = win32gui.GetForegroundWindow()
pid = win32process.GetWindowThreadProcessId(hwnd)
# Get process name and window title
```

**macOS**:

```python
# Uses Swift/JXA
# Requires accessibility permissions
# Multiple strategies: Swift binary, JXA, AppleScript
```

**Linux**:

```python
# Uses X11
import Xlib
screen = display.screen()
window = screen.root.query_pointer().child
# Read _NET_WM_NAME and _NET_WM_PID properties
```

**AFK Detection**:

**Windows**:

```python
import ctypes
# GetLastInputInfo returns milliseconds since last input
lastInputInfo = ctypes.windll.user32.GetLastInputInfo(...)
```

**macOS**:

```python
import Quartz
# CGEventSourceSecondsSinceLastEventType
seconds = Quartz.CGEventSourceSecondsSinceLastEventType(...)
```

**Linux**:

```python
import subprocess
# X11 screensaver extension
xprintidle_output = subprocess.check_output(['xprintidle'])
```

### Security Considerations

**Local-Only by Default**:

- Server binds to `127.0.0.1` (localhost)
- No remote access without explicit configuration
- No authentication required (assumes trusted local environment)

**CORS Configuration**:

- Configurable CORS origins
- Required for browser extension communication
- Default: restricted to localhost

**Data Privacy**:

- All data stored locally
- No telemetry or analytics
- User can redact sensitive data via queries
- Export/import for user-controlled backups

---

## Component Integration

### Startup Sequence

**Normal Operation** (via aw-qt):

```
1. User launches aw-qt
           ↓
2. aw-qt Manager discovers modules
   - Scans for aw-* executables
   - Builds module list
           ↓
3. aw-qt starts autostart modules
   - Priority: aw-server-rust (or aw-server)
   - Then: aw-watcher-window, aw-watcher-afk, aw-notify, etc.
           ↓
4. aw-server initializes
   - Load configuration
   - Initialize datastore
   - Start web server (Flask/Rocket)
   - Serve aw-webui static files
           ↓
5. Watchers initialize
   - Create ActivityWatchClient
   - Wait for server to be ready (wait_for_start)
   - Create/register buckets
   - Start heartbeat loops
           ↓
6. aw-notify initializes
   - Create client
   - Wait for server
   - Start alert monitoring threads
           ↓
7. System Running
   - Watchers send heartbeats continuously
   - Server processes and stores events
   - User accesses Web UI via browser
   - aw-notify sends notifications based on activity
```

**Testing Mode** (--testing flag):

- Uses different ports (5666 instead of 5600)
- Uses separate database
- Allows parallel testing and production instances
- All components support --testing flag

### Inter-Component Dependencies

**Dependency Graph**:

```
aw-qt (manager)
  ├─ aw-server (required)
  │   ├─ aw-core (Python library)
  │   │   ├─ aw_datastore
  │   │   ├─ aw_query
  │   │   └─ aw_transform
  │   └─ aw-webui (embedded static files)
  │
  ├─ aw-watcher-window (optional)
  │   ├─ aw-client (Python library)
  │   └─ aw-core (Python library)
  │
  ├─ aw-watcher-afk (optional)
  │   ├─ aw-client
  │   └─ aw-core
  │
  └─ aw-notify (optional)
      ├─ aw-client
      └─ aw-core
```

**Bucket Naming Convention**:

```
{client-name}_{hostname}

Examples:
- aw-watcher-window_laptop
- aw-watcher-afk_laptop
- aw-watcher-web-chrome_laptop
```

This ensures unique buckets per device and watcher type.

### Version Compatibility

**Server API Versioning**:

- API endpoint prefix: `/api/0/`
- Version 0 = current API
- Breaking changes will increment version

**Client-Server Compatibility**:

- Clients should work with newer servers
- Servers may not support older client versions
- Recommended: Keep all components at same version

---

## Extension Ecosystem

### Official Extensions

**aw-watcher-web**:

- Browser extension (Chrome, Firefox)
- Tracks active browser tab
- Records URL, title, domain
- Incognito mode support (optional)

**aw-watcher-input**:

- Tracks detailed keyboard/mouse activity
- Keystroke counting
- Mouse movement tracking
- More detailed than aw-watcher-afk

**Editor Watchers**:

- **aw-watcher-vim**: Vim/Neovim plugin
- **aw-watcher-vscode**: VS Code extension
- **aw-watcher-jetbrains**: IntelliJ IDEA, PyCharm, etc.
- Tracks file paths, languages, project names

**aw-sync**:

- Synchronize data across devices
- Uses file sync (Dropbox, Syncthing, etc.)
- Decentralized sync model
- Located in aw-server-rust repository

### Creating Custom Watchers

**Minimal Watcher Example**:

```python
from aw_client import ActivityWatchClient
from aw_core.models import Event
from datetime import datetime, timezone

# Initialize client
client = ActivityWatchClient("my-watcher", testing=False)

# Create bucket
bucket_id = f"my-watcher_{client.client_hostname}"
client.create_bucket(bucket_id, event_type="custom-data", queued=True)

# Main loop
with client:
    while True:
        # Collect your data
        data = {"my_key": "my_value"}

        # Create event
        event = Event(
            timestamp=datetime.now(timezone.utc),
            data=data
        )

        # Send heartbeat (or insert_event)
        client.heartbeat(
            bucket_id,
            event,
            pulsetime=5.0,  # seconds
            queued=True
        )

        sleep(1)  # Poll interval
```

**Best Practices**:

1. Use heartbeat API for continuous state tracking
2. Use insert_event for discrete events
3. Set queued=True for offline resilience
4. Include hostname in bucket_id
5. Handle errors gracefully
6. Respect user privacy (avoid sensitive data)

### Query Examples

**Basic Activity Query**:

```javascript
// Find window watcher bucket
window_bucket = find_bucket("aw-watcher-window_");

// Get events from today
events = query_bucket(window_bucket);

// Filter by app
chrome_events = filter_keyvals(events, "app", "Chrome");

// Merge consecutive events
merged = merge_events_by_keys(events, ["app", "title"]);

// Sort by duration
top_windows = sort_by_duration(merged);

RETURN = top_windows;
```

**Category Time Calculation**:

```javascript
// Get window and AFK buckets
window_bucket = find_bucket("aw-watcher-window_");
afk_bucket = find_bucket("aw-watcher-afk_");

// Get events
window_events = query_bucket(window_bucket);
afk_events = query_bucket(afk_bucket);

// Filter to not-afk periods
not_afk = filter_keyvals(afk_events, "status", "not-afk");

// Only include window events during not-afk
events = filter_period_intersect(window_events, not_afk);

// Calculate time per category (requires category rules)
categorized = categorize(events, category_rules);
by_category = merge_events_by_keys(categorized, ["$category"]);
sorted = sort_by_duration(by_category);

RETURN = sorted;
```

---

## Summary

ActivityWatch is a well-architected, modular time-tracking system with the following strengths:

### Architectural Strengths

1. **Separation of Concerns**: Clear boundaries between data collection, storage, and presentation
2. **Extensibility**: Easy to add new watchers and data sources
3. **Language Agnostic**: Components can be written in any language (Python, Rust, JavaScript)
4. **Resilient**: Queue-based architecture handles network failures gracefully
5. **Privacy-First**: All data stays local, no cloud dependency

### Component Relationships

- **aw-qt**: Orchestrates all components
- **aw-server**: Central hub for data storage and API
- **aw-core**: Shared library for data models and utilities
- **aw-client**: Simplifies watcher development
- **Watchers**: Independent data collectors
- **aw-webui**: User interface for visualization
- **aw-notify**: Proactive user engagement

### Data Flow Summary

```
System Events → Watchers → (Heartbeat API) → Server → Datastore
                                                 ↓
                                            Query Engine
                                                 ↓
                                              Web UI
```

### Extension Points

1. **Custom Watchers**: Track any data source
2. **Query Functions**: Add new data transformations
3. **Storage Backends**: Implement new storage adapters
4. **UI Visualizations**: Add custom views in aw-webui
5. **Notification Rules**: Extend aw-notify with custom alerts

---

## Technical Stack Summary

**Languages**:

- Python 3.8+ (server, watchers, core libraries)
- Rust (alternative server implementation)
- TypeScript/JavaScript (web UI)
- Platform-specific: Swift (macOS), Win32 API (Windows), X11 (Linux)

**Frameworks & Libraries**:

- **Backend**: Flask (Python), Rocket (Rust)
- **Frontend**: Vue.js 3, Vite, Pinia
- **Database**: SQLite (Peewee ORM for Python)
- **Client**: Requests (HTTP), persistqueue

**Build & Deployment**:

- Python: Poetry (dependency management)
- Rust: Cargo
- JavaScript: npm/Vite
- Packaging: PyInstaller (bundled executables)

---

_Report Generated: November 29, 2025_
_ActivityWatch Version: 0.13.2_
