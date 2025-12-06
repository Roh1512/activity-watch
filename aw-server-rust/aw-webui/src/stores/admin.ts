import { defineStore } from 'pinia';
import axios from 'axios';

interface AdminState {
  token: string | null;
  username: string | null;
  role: string | null;
  expiresAt: string | null;
  users: any[];
  dashboardStats: any | null;
}

export const useAdminStore = defineStore('admin', {
  state: (): AdminState => ({
    token: localStorage.getItem('admin_token'),
    username: localStorage.getItem('admin_username'),
    role: localStorage.getItem('admin_role'),
    expiresAt: localStorage.getItem('admin_expires_at'),
    users: [],
    dashboardStats: null,
  }),

  getters: {
    isAuthenticated: (state): boolean => {
      if (!state.token || !state.expiresAt) {
        return false;
      }
      // Check if token is expired
      const expiryDate = new Date(state.expiresAt);
      return expiryDate > new Date();
    },

    authHeaders: (state) => {
      return state.token ? { Authorization: `Bearer ${state.token}` } : {};
    },
  },

  actions: {
    async login(username: string, password: string) {
      try {
        const response = await axios.post('/api/0/admin/login', {
          username,
          password,
        });

        const { token, username: user, role, expires_at } = response.data;

        // Save to state and localStorage
        this.token = token;
        this.username = user;
        this.role = role;
        this.expiresAt = expires_at;

        localStorage.setItem('admin_token', token);
        localStorage.setItem('admin_username', user);
        localStorage.setItem('admin_role', role);
        localStorage.setItem('admin_expires_at', expires_at);

        return true;
      } catch (error: any) {
        console.error('Login error:', error);
        throw new Error(error.response?.data?.message || 'Login failed');
      }
    },

    logout() {
      this.token = null;
      this.username = null;
      this.role = null;
      this.expiresAt = null;
      this.users = [];
      this.dashboardStats = null;

      localStorage.removeItem('admin_token');
      localStorage.removeItem('admin_username');
      localStorage.removeItem('admin_role');
      localStorage.removeItem('admin_expires_at');
    },

    async fetchDashboardStats() {
      try {
        const response = await axios.get('/api/0/admin/dashboard', {
          headers: this.authHeaders,
        });
        this.dashboardStats = response.data;
        return response.data;
      } catch (error) {
        console.error('Failed to fetch dashboard stats:', error);
        throw error;
      }
    },

    async fetchUsers() {
      try {
        const response = await axios.get('/api/0/admin/users', {
          headers: this.authHeaders,
        });
        this.users = response.data;
        return response.data;
      } catch (error) {
        console.error('Failed to fetch users:', error);
        throw error;
      }
    },

    async fetchUserActivity(userId: string, start?: string, end?: string) {
      try {
        const params: any = {};
        if (start) params.start = start;
        if (end) params.end = end;

        const response = await axios.get(`/api/0/admin/users/${userId}/activity`, {
          headers: this.authHeaders,
          params,
        });
        return response.data;
      } catch (error) {
        console.error('Failed to fetch user activity:', error);
        throw error;
      }
    },

    async fetchUserAFKEvents(userId: string, start?: string, end?: string, limit?: number) {
      try {
        const params: any = { event_type: 'afk' };
        if (start) params.start = start;
        if (end) params.end = end;
        if (limit) params.limit = limit;

        const response = await axios.get(`/api/0/admin/users/${userId}/events`, {
          headers: this.authHeaders,
          params,
        });
        return response.data;
      } catch (error) {
        console.error('Failed to fetch user AFK events:', error);
        throw error;
      }
    },

    async fetchUserWindowEvents(userId: string, start?: string, end?: string, limit?: number) {
      try {
        const params: any = { event_type: 'window' };
        if (start) params.start = start;
        if (end) params.end = end;
        if (limit) params.limit = limit;

        const response = await axios.get(`/api/0/admin/users/${userId}/events`, {
          headers: this.authHeaders,
          params,
        });
        return response.data;
      } catch (error) {
        console.error('Failed to fetch user window events:', error);
        throw error;
      }
    },

    async fetchUserRawData(userId: string) {
      try {
        const response = await axios.get(`/api/0/admin/users/${userId}/raw`, {
          headers: this.authHeaders,
        });
        return response.data;
      } catch (error) {
        console.error('Failed to fetch user raw data:', error);
        throw error;
      }
    },

    async disableUser(userId: string) {
      try {
        await axios.post(`/api/0/admin/users/${userId}/disable`, null, {
          headers: this.authHeaders,
        });
        // Refresh users list
        await this.fetchUsers();
      } catch (error) {
        console.error('Failed to disable user:', error);
        throw error;
      }
    },

    async enableUser(userId: string) {
      try {
        await axios.post(`/api/0/admin/users/${userId}/enable`, null, {
          headers: this.authHeaders,
        });
        // Refresh users list
        await this.fetchUsers();
      } catch (error) {
        console.error('Failed to enable user:', error);
        throw error;
      }
    },

    async downloadWatchers(platform: string) {
      try {
        const response = await axios.get(`/api/0/admin/download-installer?platform=${platform}`, {
          headers: this.authHeaders,
          responseType: 'blob',
        });

        // Create a blob URL and trigger download
        const blob = new Blob([response.data], { type: 'application/octet-stream' });
        const url = window.URL.createObjectURL(blob);
        const link = document.createElement('a');
        link.href = url;
        
        // Determine filename based on platform
        const filename = platform === 'windows' 
          ? 'activitywatch-watchers-setup.exe'
          : `activitywatch-watchers-${platform}.exe`;
        
        link.setAttribute('download', filename);
        document.body.appendChild(link);
        link.click();
        document.body.removeChild(link);
        window.URL.revokeObjectURL(url);
      } catch (error: any) {
        console.error('Failed to download watchers:', error);
        throw new Error(error.response?.data?.message || 'Failed to download installer');
      }
    },
  },
});

