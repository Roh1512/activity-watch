"""
User registration module for ActivityWatch client watchers.
Provides GUI for user registration and credential storage.
"""

import json
import logging
import os
import time
import tkinter as tk
from tkinter import ttk, messagebox
from typing import Optional, Tuple
import requests
import tempfile

from aw_core.dirs import get_data_dir


logger = logging.getLogger(__name__)


class RegistrationDialog:
    """GUI dialog for user registration and login"""
    
    def __init__(self, server_url: str = "http://127.0.0.1:5600"):
        self.server_url = server_url
        self.user_id = None
        self.user_token = None
        self.success = False
        self.mode = "register"  # "register" or "login"
        
        self.root = tk.Tk()
        self.root.title("ActivityWatch - Register or Login")
        self.root.geometry("500x500")
        self.root.resizable(False, False)
        
        self._create_widgets()
    
    def _create_widgets(self):
        """Create the registration/login form widgets"""
        # Mode selection buttons
        mode_frame = ttk.Frame(self.root)
        mode_frame.pack(pady=10)
        
        self.register_mode_btn = ttk.Button(
            mode_frame,
            text="Register",
            command=lambda: self._switch_mode("register"),
            width=15
        )
        self.register_mode_btn.pack(side=tk.LEFT, padx=5)
        
        self.login_mode_btn = ttk.Button(
            mode_frame,
            text="Login",
            command=lambda: self._switch_mode("login"),
            width=15
        )
        self.login_mode_btn.pack(side=tk.LEFT, padx=5)
        
        # Title (will be updated based on mode)
        self.title_label = tk.Label(
            self.root,
            text="User Registration",
            font=("Arial", 16, "bold")
        )
        self.title_label.pack(pady=10)
        
        # Information label (will be updated based on mode)
        self.info_label = tk.Label(
            self.root,
            text="Please provide your information to register with the ActivityWatch server.",
            wraplength=450,
            justify=tk.CENTER
        )
        self.info_label.pack(pady=10)
        
        # Form frame
        self.form = ttk.Frame(self.root, padding=20)
        self.form.pack(fill=tk.BOTH, expand=True)
        
        # Email field (always visible)
        ttk.Label(self.form, text="Email: *").grid(row=0, column=0, sticky=tk.W, pady=5)
        self.email_entry = ttk.Entry(self.form, width=40)
        self.email_entry.grid(row=0, column=1, pady=5, padx=10)
        
        # Password field (always visible)
        ttk.Label(self.form, text="Password: *").grid(row=1, column=0, sticky=tk.W, pady=5)
        self.password_entry = ttk.Entry(self.form, width=40, show="*")
        self.password_entry.grid(row=1, column=1, pady=5, padx=10)
        
        # Name field (register mode only)
        self.name_label = ttk.Label(self.form, text="Name: *")
        self.name_entry = ttk.Entry(self.form, width=40)
        
        # Department field (register mode only)
        self.department_label = ttk.Label(self.form, text="Department:")
        self.department_entry = ttk.Entry(self.form, width=40)
        
        # Employee ID field (register mode only)
        self.employee_id_label = ttk.Label(self.form, text="Employee ID:")
        self.employee_id_entry = ttk.Entry(self.form, width=40)
        
        # Manager field (register mode only)
        self.manager_label = ttk.Label(self.form, text="Manager:")
        self.manager_entry = ttk.Entry(self.form, width=40)
        
        # Action buttons
        button_frame = ttk.Frame(self.root)
        button_frame.pack(pady=20)
        
        self.action_btn = ttk.Button(
            button_frame,
            text="Register",
            command=self._handle_action,
            width=15
        )
        self.action_btn.pack(side=tk.LEFT, padx=10)
        
        cancel_btn = ttk.Button(
            button_frame,
            text="Cancel",
            command=self._cancel,
            width=15
        )
        cancel_btn.pack(side=tk.LEFT, padx=10)
        
        # Status label
        self.status_label = tk.Label(
            self.root,
            text="",
            fg="blue"
        )
        self.status_label.pack()
        
        # Initialize with register mode
        self._switch_mode("register")
    
    def _switch_mode(self, mode: str):
        """Switch between register and login modes"""
        self.mode = mode
        
        if mode == "register":
            self.title_label.config(text="User Registration")
            self.info_label.config(text="Please provide your information to register with the ActivityWatch server.")
            self.action_btn.config(text="Register", command=self._register)
            self.register_mode_btn.config(state=tk.DISABLED)
            self.login_mode_btn.config(state=tk.NORMAL)
            
            # Show registration fields
            self.name_label.grid(row=2, column=0, sticky=tk.W, pady=5)
            self.name_entry.grid(row=2, column=1, pady=5, padx=10)
            self.department_label.grid(row=3, column=0, sticky=tk.W, pady=5)
            self.department_entry.grid(row=3, column=1, pady=5, padx=10)
            self.employee_id_label.grid(row=4, column=0, sticky=tk.W, pady=5)
            self.employee_id_entry.grid(row=4, column=1, pady=5, padx=10)
            self.manager_label.grid(row=5, column=0, sticky=tk.W, pady=5)
            self.manager_entry.grid(row=5, column=1, pady=5, padx=10)
        else:  # login mode
            self.title_label.config(text="User Login")
            self.info_label.config(text="Enter your email and password to login.")
            self.action_btn.config(text="Login", command=self._login)
            self.register_mode_btn.config(state=tk.NORMAL)
            self.login_mode_btn.config(state=tk.DISABLED)
            
            # Hide registration fields
            self.name_label.grid_remove()
            self.name_entry.grid_remove()
            self.department_label.grid_remove()
            self.department_entry.grid_remove()
            self.employee_id_label.grid_remove()
            self.employee_id_entry.grid_remove()
            self.manager_label.grid_remove()
            self.manager_entry.grid_remove()
    
    def _validate_fields(self) -> bool:
        """Validate required fields based on current mode"""
        email = self.email_entry.get().strip()
        password = self.password_entry.get().strip()
        
        if not email:
            messagebox.showerror("Validation Error", "Email is required")
            return False
        
        if "@" not in email:
            messagebox.showerror("Validation Error", "Please enter a valid email address")
            return False
        
        if not password:
            messagebox.showerror("Validation Error", "Password is required")
            return False
        
        if len(password) < 8:
            messagebox.showerror("Validation Error", "Password must be at least 8 characters long")
            return False
        
        if self.mode == "register":
            name = self.name_entry.get().strip()
            if not name:
                messagebox.showerror("Validation Error", "Name is required")
                return False
        
        return True
    
    def _handle_action(self):
        """Handle action button click (register or login)"""
        if self.mode == "register":
            self._register()
        else:
            self._login()
    
    def _login(self):
        """Handle login button click"""
        if not self._validate_fields():
            return
        
        # Disable button during login
        self.action_btn.config(state=tk.DISABLED)
        self.status_label.config(text="Logging in...", fg="blue")
        self.root.update()
        
        try:
            # Prepare login data
            data = {
                "email": self.email_entry.get().strip(),
                "password": self.password_entry.get().strip(),
            }
            
            # Send login request
            response = requests.post(
                f"{self.server_url}/api/0/login",
                json=data,
                timeout=100
            )
            
            if response.status_code == 200:
                result = response.json()
                self.user_id = result["user_id"]
                self.user_token = result["user_token"]
                self.success = True
                
                self.status_label.config(text="Login successful!", fg="green")
                
                # Show success message
                messagebox.showinfo(
                    "Login Successful",
                    f"Welcome back!\n\n"
                    f"Your credentials have been updated and saved securely."
                )
                
                self.root.quit()
            elif response.status_code == 401:
                self.status_label.config(
                    text="Login failed: Invalid email or password",
                    fg="red"
                )
                self.action_btn.config(state=tk.NORMAL)
                messagebox.showerror(
                    "Login Failed",
                    "Invalid email or password. Please try again."
                )
            else:
                self.status_label.config(
                    text=f"Login failed: {response.text}",
                    fg="red"
                )
                self.action_btn.config(state=tk.NORMAL)
                messagebox.showerror("Error", f"Login failed: {response.text}")
        
        except requests.exceptions.ConnectionError:
            self.status_label.config(
                text="Cannot connect to server. Please check the server is running.",
                fg="red"
            )
            self.action_btn.config(state=tk.NORMAL)
            messagebox.showerror(
                "Connection Error",
                "Cannot connect to the ActivityWatch server.\n"
                "Please ensure the server is running and try again."
            )
        
        except Exception as e:
            logger.exception("Login error")
            self.status_label.config(
                text=f"Error: {str(e)}",
                fg="red"
            )
            self.action_btn.config(state=tk.NORMAL)
            messagebox.showerror("Error", f"Login failed: {str(e)}")
    
    def _register(self):
        """Handle registration button click"""
        if not self._validate_fields():
            return
        
        # Disable button during registration
        self.action_btn.config(state=tk.DISABLED)
        self.status_label.config(text="Registering...", fg="blue")
        self.root.update()
        
        try:
            # Prepare registration data
            data = {
                "name": self.name_entry.get().strip(),
                "email": self.email_entry.get().strip(),
                "password": self.password_entry.get().strip(),
                "department": self.department_entry.get().strip() or None,
                "employee_id": self.employee_id_entry.get().strip() or None,
                "manager": self.manager_entry.get().strip() or None,
            }
            
            # Send registration request
            response = requests.post(
                f"{self.server_url}/api/0/register",
                json=data,
                timeout=100
            )
            
            if response.status_code == 200:
                result = response.json()
                self.user_id = result["user_id"]
                self.user_token = result["user_token"]
                self.success = True
                
                self.status_label.config(text="Registration successful!", fg="green")
                
                # Show success message with token
                messagebox.showinfo(
                    "Registration Successful",
                    f"Your registration is complete!\n\n"
                    f"User ID: {self.user_id}\n\n"
                    f"Your credentials have been saved securely.\n"
                    f"Please keep this information safe."
                )
                
                self.root.quit()
            else:
                self.status_label.config(
                    text=f"Registration failed: {response.text}",
                    fg="red"
                )
                self.action_btn.config(state=tk.NORMAL)
                messagebox.showerror("Error", f"Registration failed: {response.text}")
        
        except requests.exceptions.ConnectionError:
            self.status_label.config(
                text="Cannot connect to server. Please check the server is running.",
                fg="red"
            )
            self.action_btn.config(state=tk.NORMAL)
            messagebox.showerror(
                "Connection Error",
                "Cannot connect to the ActivityWatch server.\n"
                "Please ensure the server is running and try again."
            )
        
        except Exception as e:
            logger.exception("Registration error")
            self.status_label.config(
                text=f"Error: {str(e)}",
                fg="red"
            )
            self.action_btn.config(state=tk.NORMAL)
            messagebox.showerror("Error", f"Registration failed: {str(e)}")
    
    def _cancel(self):
        """Handle cancel button click"""
        action = "register" if self.mode == "register" else "login"
        if messagebox.askyesno(
            f"Cancel {action.capitalize()}",
            f"Are you sure you want to cancel?\n"
            f"You will need to {action} to use ActivityWatch."
        ):
            self.root.quit()
    
    def show(self) -> Tuple[Optional[str], Optional[str]]:
        """Show the registration dialog and return credentials"""
        self.root.mainloop()
        self.root.destroy()
        
        if self.success:
            return self.user_id, self.user_token
        return None, None


def get_credentials_path() -> str:
    """Get the path to the credentials file"""
    data_dir = get_data_dir("aw-client")
    return os.path.join(data_dir, "user_credentials.json")


def save_credentials(user_id: str, user_token: str) -> None:
    """Save user credentials to file"""
    credentials = {
        "user_id": user_id,
        "user_token": user_token
    }
    
    cred_path = get_credentials_path()
    os.makedirs(os.path.dirname(cred_path), exist_ok=True)
    
    with open(cred_path, 'w') as f:
        json.dump(credentials, f)
    
    # Set restrictive permissions (owner read/write only)
    if os.name != 'nt':  # Not Windows
        os.chmod(cred_path, 0o600)
    
    logger.info(f"Credentials saved to {cred_path}")


def load_credentials() -> Tuple[Optional[str], Optional[str]]:
    """Load user credentials from file"""
    cred_path = get_credentials_path()
    
    if not os.path.exists(cred_path):
        return None, None
    
    try:
        with open(cred_path, 'r') as f:
            credentials = json.load(f)
        
        return credentials.get("user_id"), credentials.get("user_token")
    except Exception as e:
        logger.error(f"Failed to load credentials: {e}")
        return None, None


def credentials_exist() -> bool:
    """Check if credentials file exists"""
    return os.path.exists(get_credentials_path())


def verify_credentials(server_url: str, user_id: str, user_token: str) -> bool:
    """Verify credentials with the server"""
    try:
        response = requests.post(
            f"{server_url}/api/0/register/verify",
            json={"user_id": user_id, "user_token": user_token},
            timeout=100
        )
        return response.status_code == 200
    except Exception as e:
        logger.error(f"Failed to verify credentials: {e}")
        return False


# Lock file path for preventing multiple dialogs
_LOCK_FILE = os.path.join(tempfile.gettempdir(), "aw_registration_dialog.lock")
_LOCK_TIMEOUT = 60  # Maximum time to wait for another dialog (seconds)


def _acquire_lock():
    """Try to acquire a lock for showing the registration dialog. Returns True if lock acquired."""
    # Check if lock file exists and is recent
    if os.path.exists(_LOCK_FILE):
        try:
            # Check if lock is stale (older than timeout)
            lock_age = time.time() - os.path.getmtime(_LOCK_FILE)
            if lock_age > _LOCK_TIMEOUT:
                logger.warning(f"Removing stale lock file (age: {lock_age:.1f}s)")
                os.remove(_LOCK_FILE)
            else:
                # Another dialog is already showing, wait for it to complete
                logger.info("Registration dialog already showing, waiting for completion...")
                # Wait up to timeout seconds for the lock to be released
                wait_time = 0
                while os.path.exists(_LOCK_FILE) and wait_time < _LOCK_TIMEOUT:
                    time.sleep(0.5)
                    wait_time += 0.5
                    try:
                        lock_age = time.time() - os.path.getmtime(_LOCK_FILE)
                        if lock_age > _LOCK_TIMEOUT:
                            logger.warning("Lock file timeout, removing stale lock")
                            os.remove(_LOCK_FILE)
                            break
                    except OSError:
                        # Lock file was removed by another process
                        break
                
                # Check if credentials were created while waiting
                if credentials_exist():
                    user_id, user_token = load_credentials()
                    if user_id and user_token:
                        logger.info("Credentials found after waiting for dialog")
                        return False  # Don't show dialog, credentials exist
                
                # If lock still exists, another dialog is still showing
                if os.path.exists(_LOCK_FILE):
                    logger.warning("Another registration dialog is still active, skipping")
                    return False
        except Exception as e:
            logger.warning(f"Error checking lock file: {e}, continuing anyway")
    
    # Create lock file
    try:
        with open(_LOCK_FILE, 'w') as f:
            f.write(str(os.getpid()))
        return True
    except Exception as e:
        logger.error(f"Failed to create lock file: {e}")
        return True  # Continue anyway if lock creation fails


def _release_lock():
    """Release the registration dialog lock."""
    try:
        if os.path.exists(_LOCK_FILE):
            os.remove(_LOCK_FILE)
    except Exception as e:
        logger.warning(f"Failed to remove lock file: {e}")


def get_server_url_from_config() -> str:
    """
    Get server URL from embedded config or fallback to default.
    Priority: embedded config > environment variable > default
    """
    from .config import get_embedded_server_url
    
    # Try embedded config first
    embedded_url = get_embedded_server_url()
    if embedded_url:
        hostname, port, protocol = embedded_url
        return f"{protocol}://{hostname}:{port}"
    
    # Try environment variable
    server_url = os.environ.get("AW_SERVER_URL")
    if server_url:
        logger.info(f"Using server URL from environment: {server_url}")
        return server_url
    
    # Fallback to default
    return "http://127.0.0.1:5600"


def ensure_registered(server_url: Optional[str] = None) -> Tuple[Optional[str], Optional[str]]:
    """
    Ensure user is registered. If not, show registration dialog.
    Returns (user_id, user_token) or (None, None) if registration fails.
    Uses a lock mechanism to prevent multiple dialogs from showing simultaneously.
    
    Args:
        server_url: Optional server URL. If not provided, will try to get from config.
    """
    # Get server URL if not provided
    if not server_url:
        server_url = get_server_url_from_config()
        logger.info(f"Using server URL: {server_url}")
    
    # Check if credentials exist
    if credentials_exist():
        user_id, user_token = load_credentials()
        if user_id and user_token:
            # Verify with server
            if verify_credentials(server_url, user_id, user_token):
                logger.info("User credentials verified")
                return user_id, user_token
            else:
                logger.warning("Stored credentials are invalid, re-registering")
    
    # Try to acquire lock before showing dialog
    if not _acquire_lock():
        # Another dialog is showing or credentials were created while waiting
        # Check credentials again
        if credentials_exist():
            user_id, user_token = load_credentials()
            if user_id and user_token:
                logger.info("Using credentials created by another process")
                return user_id, user_token
        logger.warning("Could not acquire lock, skipping dialog")
        return None, None
    
    try:
        # Show registration dialog
        logger.info("No valid credentials found, showing registration dialog")
        dialog = RegistrationDialog(server_url)
        user_id, user_token = dialog.show()
        
        if user_id and user_token:
            save_credentials(user_id, user_token)
            return user_id, user_token
        
        return None, None
    finally:
        # Always release the lock
        _release_lock()


if __name__ == "__main__":
    # Test the registration dialog
    logging.basicConfig(level=logging.INFO)
    user_id, token = ensure_registered()
    if user_id:
        print(f"Registered with user_id: {user_id}")
    else:
        print("Registration cancelled or failed")

