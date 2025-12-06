<template>
  <div class="admin-dashboard">
    <div class="dashboard-header">
      <h1>Admin Dashboard</h1>
      <div class="header-actions">
        <span class="welcome-text">Welcome, {{ adminStore.username }}</span>
        <button @click="handleLogout" class="btn btn-outline">Logout</button>
      </div>
    </div>

    <!-- Statistics Cards -->
    <div class="stats-grid" v-if="stats">
      <div class="stat-card">
        <div class="stat-icon">👥</div>
        <div class="stat-content">
          <div class="stat-value">{{ stats.total_users }}</div>
          <div class="stat-label">Total Users</div>
        </div>
      </div>

      <div class="stat-card">
        <div class="stat-icon">✅</div>
        <div class="stat-content">
          <div class="stat-value">{{ stats.active_users_today }}</div>
          <div class="stat-label">Active Today</div>
        </div>
      </div>

      <div class="stat-card">
        <div class="stat-icon">📅</div>
        <div class="stat-content">
          <div class="stat-value">{{ stats.active_users_this_week }}</div>
          <div class="stat-label">Active This Week</div>
        </div>
      </div>

      <div class="stat-card">
        <div class="stat-icon">📊</div>
        <div class="stat-content">
          <div class="stat-value">{{ stats.total_events_today }}</div>
          <div class="stat-label">Events Today</div>
        </div>
      </div>

      <div class="stat-card">
        <div class="stat-icon">🗂️</div>
        <div class="stat-content">
          <div class="stat-value">{{ stats.total_buckets }}</div>
          <div class="stat-label">Total Buckets</div>
        </div>
      </div>
    </div>

    <!-- Users Table -->
    <div class="users-section">
      <div class="section-header">
        <h2>Users</h2>
        <div class="header-controls">
          <div class="date-range-controls">
            <label>Date Range:</label>
            <select v-model="dateRange" @change="onDateRangeChange" class="form-control date-select">
              <option value="24h">Last 24 Hours</option>
              <option value="7d">Last 7 Days</option>
              <option value="30d">Last 30 Days</option>
              <option value="custom">Custom</option>
            </select>
            <div v-if="dateRange === 'custom'" class="custom-date-inputs">
              <input v-model="customStartDate" type="date" class="form-control" />
              <input v-model="customEndDate" type="date" class="form-control" />
            </div>
          </div>
          <div class="search-box">
            <input
              v-model="searchQuery"
              type="text"
              placeholder="Search users..."
              class="form-control"
            />
          </div>
        </div>
      </div>

      <div v-if="loading" class="loading-state">
        <div class="spinner"></div>
        <p>Loading users...</p>
      </div>

      <div v-else-if="error" class="error-state">
        <p>Error loading users: {{ error }}</p>
        <button @click="loadData" class="btn btn-primary">Retry</button>
      </div>

      <div v-else class="table-responsive">
        <table class="users-table">
          <thead>
            <tr>
              <th style="width: 40px;"></th>
              <th @click="sortBy('name')">
                Name
                <span v-if="sortColumn === 'name'">{{ sortDirection === 'asc' ? '↑' : '↓' }}</span>
              </th>
              <th @click="sortBy('email')">
                Email
                <span v-if="sortColumn === 'email'">{{ sortDirection === 'asc' ? '↑' : '↓' }}</span>
              </th>
              <th>Department</th>
              <th @click="sortBy('last_active')">
                Last Active
                <span v-if="sortColumn === 'last_active'">{{
                  sortDirection === 'asc' ? '↑' : '↓'
                }}</span>
              </th>
              <th>IP Address</th>
              <th>Status</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            <template v-for="user in filteredAndSortedUsers">
              <tr :key="user.user_id">
                <td class="expand-cell">
                  <button
                    @click="toggleUserExpansion(user.user_id)"
                    class="expand-btn"
                    :class="{ expanded: isUserExpanded(user.user_id) }"
                  >
                    ▶
                  </button>
                </td>
                <td>{{ user.name }}</td>
                <td>{{ user.email }}</td>
                <td>{{ user.department || '-' }}</td>
                <td>{{ formatDate(user.last_active) }}</td>
                <td>{{ user.ip_address || '-' }}</td>
                <td>
                  <span :class="['status-badge', user.is_active ? 'active' : 'inactive']">
                    {{ user.is_active ? 'Active' : 'Inactive' }}
                  </span>
                </td>
                <td class="actions-cell">
                  <button @click="viewUserActivity(user.user_id)" class="btn btn-sm btn-primary">
                    View
                  </button>
                  <button
                    @click="downloadUserRawData(user.user_id)"
                    class="btn btn-sm btn-outline"
                  >
                    Download Raw Data
                  </button>
                  <button
                    v-if="user.is_active"
                    @click="toggleUserStatus(user.user_id, false)"
                    class="btn btn-sm btn-danger"
                  >
                    Disable
                  </button>
                  <button
                    v-else
                    @click="toggleUserStatus(user.user_id, true)"
                    class="btn btn-sm btn-success"
                  >
                    Enable
                  </button>
                </td>
              </tr>
              <tr v-if="isUserExpanded(user.user_id)" :key="`expanded-${user.user_id}`" class="expanded-row">
                <td colspan="8" class="expanded-content">
                  <div v-if="loadingEvents[user.user_id]" class="loading-events">
                    <div class="spinner-small"></div>
                    <span>Loading activity...</span>
                  </div>
                  <div v-else-if="eventErrors[user.user_id]" class="error-events">
                    <p>Error loading events: {{ eventErrors[user.user_id] }}</p>
                    <button @click="loadUserEvents(user.user_id)" class="btn btn-sm btn-primary">Retry</button>
                  </div>
                  <div v-else class="timeline-container">
                    <!-- Timeline Controls -->
                    <div class="timeline-controls">
                      <div class="control-group">
                        <label>
                          <input type="checkbox" v-model="showAFK" />
                          Show AFK
                        </label>
                        <label>
                          <input type="checkbox" v-model="showWindow" />
                          Show Window
                        </label>
                      </div>
                    </div>

                    <!-- Timeline Visualization -->
                    <div v-if="getTimelineBuckets(user.user_id).length > 0" class="timeline-visualization">
                      <vis-timeline
                        :buckets="getTimelineBuckets(user.user_id)"
                        :showRowLabels="true"
                        :queriedInterval="getQueriedInterval()"
                      />
                    </div>
                    <div v-else class="no-timeline-data">
                      <p>No activity data available for the selected date range</p>
                    </div>
                  </div>
                </td>
              </tr>
            </template>
          </tbody>
        </table>

        <div v-if="filteredAndSortedUsers.length === 0" class="no-results">
          <p>No users found</p>
        </div>
      </div>
    </div>
  </div>
</template>

<script lang="ts">
import { defineComponent } from 'vue';
import moment from 'moment';
import { useAdminStore } from '../stores/admin';

export default defineComponent({
  name: 'AdminDashboard',
  data() {
    return {
      searchQuery: '',
      sortColumn: 'last_active',
      sortDirection: 'desc' as 'asc' | 'desc',
      loading: true,
      error: '',
      stats: null as any,
      expandedUsers: new Set<string>(),
      userEvents: {} as Record<string, { afk: any[]; window: any[] }>,
      loadingEvents: {} as Record<string, boolean>,
      eventErrors: {} as Record<string, string>,
      dateRange: '24h' as '24h' | '7d' | '30d' | 'custom',
      customStartDate: '',
      customEndDate: '',
      showAFK: true,
      showWindow: true,
    };
  },
  setup() {
    const adminStore = useAdminStore();
    return { adminStore };
  },
  computed: {
    filteredAndSortedUsers() {
      let users = [...this.adminStore.users];

      // Filter by search query
      if (this.searchQuery) {
        const query = this.searchQuery.toLowerCase();
        users = users.filter(
          (user) =>
            user.name.toLowerCase().includes(query) ||
            user.email.toLowerCase().includes(query) ||
            (user.department && user.department.toLowerCase().includes(query))
        );
      }

      // Sort
      users.sort((a, b) => {
        let aVal = a[this.sortColumn];
        let bVal = b[this.sortColumn];

        if (aVal === null || aVal === undefined) aVal = '';
        if (bVal === null || bVal === undefined) bVal = '';

        if (typeof aVal === 'string') {
          aVal = aVal.toLowerCase();
          bVal = bVal.toLowerCase();
        }

        if (this.sortDirection === 'asc') {
          return aVal > bVal ? 1 : -1;
        } else {
          return aVal < bVal ? 1 : -1;
        }
      });

      return users;
    },
  },
  async mounted() {
    // Check authentication
    if (!this.adminStore.isAuthenticated) {
      this.$router.push('/admin/login');
      return;
    }

    // Initialize custom date range to default values
    const endDate = new Date();
    const startDate = new Date();
    startDate.setDate(startDate.getDate() - 7);
    this.customEndDate = endDate.toISOString().split('T')[0];
    this.customStartDate = startDate.toISOString().split('T')[0];

    await this.loadData();
  },
  methods: {
    async loadData() {
      this.loading = true;
      this.error = '';

      try {
        await Promise.all([this.adminStore.fetchDashboardStats(), this.adminStore.fetchUsers()]);

        this.stats = this.adminStore.dashboardStats;
      } catch (err: any) {
        console.error('Failed to load dashboard data:', err);
        this.error = err.message || 'Failed to load data';
      } finally {
        this.loading = false;
      }
    },

    sortBy(column: string) {
      if (this.sortColumn === column) {
        this.sortDirection = this.sortDirection === 'asc' ? 'desc' : 'asc';
      } else {
        this.sortColumn = column;
        this.sortDirection = 'desc';
      }
    },

    formatDate(dateString: string | null) {
      if (!dateString) return 'Never';

      const date = new Date(dateString);
      const now = new Date();
      const diffMs = now.getTime() - date.getTime();
      const diffMins = Math.floor(diffMs / 60000);

      if (diffMins < 1) return 'Just now';
      if (diffMins < 60) return `${diffMins} min ago`;

      const diffHours = Math.floor(diffMins / 60);
      if (diffHours < 24) return `${diffHours} hour${diffHours > 1 ? 's' : ''} ago`;

      const diffDays = Math.floor(diffHours / 24);
      if (diffDays < 7) return `${diffDays} day${diffDays > 1 ? 's' : ''} ago`;

      return date.toLocaleDateString();
    },

    viewUserActivity(userId: string) {
      this.$router.push(`/admin/users/${userId}`);
    },

    async toggleUserStatus(userId: string, enable: boolean) {
      try {
        if (enable) {
          await this.adminStore.enableUser(userId);
        } else {
          await this.adminStore.disableUser(userId);
        }
      } catch (err: any) {
        alert(`Failed to ${enable ? 'enable' : 'disable'} user: ${err.message}`);
      }
    },

    async downloadUserRawData(userId: string) {
      try {
        const userData = await this.adminStore.fetchUserRawData(userId);
        const jsonString = JSON.stringify(userData, null, 2);
        const blob = new Blob([jsonString], { type: 'application/json' });
        const url = URL.createObjectURL(blob);
        const link = document.createElement('a');
        link.href = url;
        const timestamp = new Date().toISOString().replace(/[:.]/g, '-').slice(0, -5);
        link.download = `user-raw-data-${userId}-${timestamp}.json`;
        document.body.appendChild(link);
        link.click();
        document.body.removeChild(link);
        URL.revokeObjectURL(url);
      } catch (err: any) {
        alert(`Failed to download raw data: ${err.message}`);
      }
    },

    handleLogout() {
      this.adminStore.logout();
      this.$router.push('/admin/login');
    },

    isUserExpanded(userId: string): boolean {
      return this.expandedUsers.has(userId);
    },

    toggleUserExpansion(userId: string) {
      if (this.expandedUsers.has(userId)) {
        this.expandedUsers.delete(userId);
      } else {
        this.expandedUsers.add(userId);
        // Load events if not already loaded
        if (!this.userEvents[userId]) {
          this.loadUserEvents(userId);
        }
      }
    },

    async loadUserEvents(userId: string) {
      this.loadingEvents[userId] = true;
      delete this.eventErrors[userId];

      try {
        const { startDate, endDate } = this.getDateRange();
        const startDateRfc3339 = startDate ? new Date(startDate + 'T00:00:00Z').toISOString() : undefined;
        const endDateRfc3339 = endDate ? new Date(endDate + 'T23:59:59Z').toISOString() : undefined;

        const [afkEvents, windowEvents] = await Promise.all([
          this.adminStore.fetchUserAFKEvents(userId, startDateRfc3339, endDateRfc3339, 100).catch((err: any) => {
            console.error('Failed to load AFK events:', err);
            return [];
          }),
          this.adminStore.fetchUserWindowEvents(userId, startDateRfc3339, endDateRfc3339, 100).catch((err: any) => {
            console.error('Failed to load window events:', err);
            return [];
          }),
        ]);

        this.userEvents[userId] = {
          afk: Array.isArray(afkEvents) ? afkEvents : [],
          window: Array.isArray(windowEvents) ? windowEvents : [],
        };
      } catch (err: any) {
        console.error('Failed to load user events:', err);
        this.eventErrors[userId] = err.message || 'Failed to load events';
      } finally {
        this.loadingEvents[userId] = false;
      }
    },

    getUserAFKEvents(userId: string): any[] {
      const events = this.userEvents[userId]?.afk || [];
      return events;
    },

    getUserWindowEvents(userId: string): any[] {
      const events = this.userEvents[userId]?.window || [];
      return events;
    },

    getAFKBucket(userId: string): any | null {
      const events = this.getUserAFKEvents(userId);
      if (events.length === 0 || !this.showAFK) return null;
      
      // Get user name from adminStore.users
      const user = this.adminStore.users.find((u: any) => u.user_id === userId);
      const userName = user?.name || userId.split('_').pop() || userId;
      
      return {
        id: `aw-watcher-afk_${userId}`,
        label: `${userName} - AFK Status`,
        type: 'afkstatus',
        events: events.map((event: any) => ({
          ...event,
          timestamp: event.timestamp,
          duration: typeof event.duration === 'number' ? event.duration : parseFloat(event.duration),
        })),
      };
    },

    getWindowBucket(userId: string): any | null {
      const events = this.getUserWindowEvents(userId);
      if (events.length === 0 || !this.showWindow) return null;
      
      // Get user name from adminStore.users
      const user = this.adminStore.users.find((u: any) => u.user_id === userId);
      const userName = user?.name || userId.split('_').pop() || userId;
      
      return {
        id: `aw-watcher-window_${userId}`,
        label: `${userName} - Window Activity`,
        type: 'currentwindow',
        events: events.map((event: any) => ({
          ...event,
          timestamp: event.timestamp,
          duration: typeof event.duration === 'number' ? event.duration : parseFloat(event.duration),
        })),
      };
    },

    getTimelineBuckets(userId: string): any[] {
      const buckets: any[] = [];
      const afkBucket = this.getAFKBucket(userId);
      const windowBucket = this.getWindowBucket(userId);
      
      if (afkBucket) buckets.push(afkBucket);
      if (windowBucket) buckets.push(windowBucket);
      
      return buckets;
    },

    getQueriedInterval(): any[] | null {
      const { startDate, endDate } = this.getDateRange();
      if (!startDate || !endDate) return null;
      
      const start = moment(startDate + 'T00:00:00Z');
      const end = moment(endDate + 'T23:59:59Z');
      return [start, end];
    },

    getDateRange(): { startDate: string; endDate: string } {
      const endDate = new Date();
      let startDate = new Date();

      switch (this.dateRange) {
        case '24h':
          startDate.setHours(startDate.getHours() - 24);
          break;
        case '7d':
          startDate.setDate(startDate.getDate() - 7);
          break;
        case '30d':
          startDate.setDate(startDate.getDate() - 30);
          break;
        case 'custom':
          if (this.customStartDate && this.customEndDate) {
            return {
              startDate: this.customStartDate,
              endDate: this.customEndDate,
            };
          }
          // Fallback to 7 days if custom dates not set
          startDate.setDate(startDate.getDate() - 7);
          break;
      }

      return {
        startDate: startDate.toISOString().split('T')[0],
        endDate: endDate.toISOString().split('T')[0],
      };
    },

    onDateRangeChange() {
      // Clear cached events when date range changes
      this.userEvents = {};
      // Reload events for expanded users
      this.expandedUsers.forEach((userId) => {
        this.loadUserEvents(userId);
      });
    },


  },
});
</script>

<style scoped>
.admin-dashboard {
  padding: 30px;
  max-width: 1400px;
  margin: 0 auto;
}

.dashboard-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 30px;
}

.dashboard-header h1 {
  font-size: 32px;
  font-weight: 700;
  color: #1a1a1a;
  margin: 0;
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 20px;
}

.welcome-text {
  font-size: 14px;
  color: #333;
}

.stats-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
  gap: 20px;
  margin-bottom: 40px;
}

.stat-card {
  background: white;
  border-radius: 10px;
  padding: 24px;
  display: flex;
  align-items: center;
  gap: 16px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
  transition: transform 0.2s;
}

.stat-card:hover {
  transform: translateY(-4px);
}

.stat-icon {
  font-size: 36px;
}

.stat-content {
  flex: 1;
}

.stat-value {
  font-size: 28px;
  font-weight: 700;
  color: #333;
}

.stat-label {
  font-size: 14px;
  color: #333;
  margin-top: 4px;
}

.users-section {
  background: white;
  border-radius: 10px;
  padding: 24px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
}

.section-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 24px;
}

.section-header h2 {
  font-size: 24px;
  font-weight: 600;
  color: #333;
  margin: 0;
}

.search-box {
  width: 300px;
}

.form-control {
  width: 100%;
  padding: 10px 16px;
  border: 1px solid #bbb;
  border-radius: 6px;
  font-size: 14px;
  color: #333;
}

.form-control::placeholder {
  color: #999;
}

.table-responsive {
  overflow-x: auto;
}

.users-table {
  width: 100%;
  border-collapse: collapse;
}

.users-table th {
  padding: 12px;
  text-align: left;
  font-weight: 600;
  color: #333;
  border-bottom: 2px solid #eee;
  cursor: pointer;
  user-select: none;
  font-size: 13px;
}

.users-table th:hover {
  background: #f8f8f8;
}

.users-table td {
  padding: 16px 12px;
  border-bottom: 1px solid #eee;
  color: #333;
}

.status-badge {
  display: inline-block;
  padding: 4px 12px;
  border-radius: 12px;
  font-size: 13px;
  font-weight: 600;
}

.status-badge.active {
  background: #c3e6cb;
  color: #155724;
  border: 1px solid #155724;
}

.status-badge.inactive {
  background: #f5c6cb;
  color: #721c24;
  border: 1px solid #721c24;
}

.actions-cell {
  display: flex;
  gap: 8px;
}

.btn {
  padding: 8px 16px;
  border: none;
  border-radius: 6px;
  font-size: 14px;
  font-weight: 600;
  cursor: pointer;
  transition: all 0.2s;
}

.btn-primary {
  background: #5568d3;
  color: white;
}

.btn-primary:hover {
  background: #4a5bc4;
}

.btn-danger {
  background: #dc3545;
  color: white;
}

.btn-danger:hover {
  background: #c82333;
}

.btn-success {
  background: #28a745;
  color: white;
}

.btn-success:hover {
  background: #218838;
}

.btn-outline {
  background: transparent;
  border: 1px solid #ddd;
  color: #333;
}

.btn-outline:hover {
  background: #f8f8f8;
}

.btn-sm {
  padding: 6px 12px;
  font-size: 13px;
}

.loading-state,
.error-state,
.no-results {
  text-align: center;
  padding: 40px;
  color: #333;
}

.spinner {
  width: 40px;
  height: 40px;
  margin: 0 auto 16px;
  border: 4px solid #f3f3f3;
  border-top: 4px solid #667eea;
  border-radius: 50%;
  animation: spin 1s linear infinite;
}

@keyframes spin {
  0% {
    transform: rotate(0deg);
  }
  100% {
    transform: rotate(360deg);
  }
}

.header-controls {
  display: flex;
  gap: 16px;
  align-items: center;
  flex-wrap: wrap;
}

.date-range-controls {
  display: flex;
  align-items: center;
  gap: 8px;
}

.date-range-controls label {
  font-size: 14px;
  color: #333;
  white-space: nowrap;
  font-weight: 600;
}

.date-select {
  width: 150px;
}

.custom-date-inputs {
  display: flex;
  gap: 8px;
}

.custom-date-inputs .form-control {
  width: 150px;
}

.expand-cell {
  padding: 8px !important;
  text-align: center;
}

.expand-btn {
  background: transparent;
  border: none;
  cursor: pointer;
  font-size: 13px;
  color: #333;
  padding: 4px 8px;
  transition: transform 0.2s;
  user-select: none;
}

.expand-btn:hover {
  color: #333;
}

.expand-btn.expanded {
  transform: rotate(90deg);
}

.expanded-row {
  background: #f8f9fa;
}

.expanded-content {
  padding: 24px !important;
  background: #f8f9fa;
}

.loading-events,
.error-events {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 20px;
  justify-content: center;
}

.spinner-small {
  width: 20px;
  height: 20px;
  border: 2px solid #f3f3f3;
  border-top: 2px solid #667eea;
  border-radius: 50%;
  animation: spin 1s linear infinite;
}

.error-events {
  color: #dc3545;
  flex-direction: column;
}

.error-events p {
  margin: 0;
}

.activity-tables {
  display: flex;
  flex-direction: column;
  gap: 24px;
}

.activity-table-section {
  background: white;
  border-radius: 8px;
  padding: 16px;
  box-shadow: 0 1px 4px rgba(0, 0, 0, 0.1);
}

.activity-table-section h3 {
  margin: 0 0 16px 0;
  font-size: 18px;
  font-weight: 600;
  color: #333;
}

.table-container {
  overflow-x: auto;
  max-height: 400px;
  overflow-y: auto;
}

.activity-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 13px;
}

.activity-table th {
  padding: 10px 12px;
  text-align: left;
  font-weight: 600;
  color: #333;
  background: #f8f9fa;
  border-bottom: 2px solid #dee2e6;
  position: sticky;
  top: 0;
  z-index: 1;
}

.activity-table td {
  padding: 10px 12px;
  border-bottom: 1px solid #e9ecef;
}

.activity-table tbody tr:hover {
  background: #f8f9fa;
}

.afk-table .afk-row {
  background: #fff5f5;
}

.afk-table .afk-row:hover {
  background: #ffe0e0;
}

.afk-table .active-row {
  background: #f0fff4;
}

.afk-table .active-row:hover {
  background: #dcfce7;
}

.afk-badge {
  background: #fee;
  color: #c33;
  border: 1px solid #fcc;
}

.active-badge {
  background: #efe;
  color: #3c3;
  border: 1px solid #cfc;
}

.window-row {
  background: white;
}

.app-name {
  font-weight: 600;
  color: #333;
}

.app-title {
  max-width: 300px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.no-events {
  text-align: center;
  padding: 20px;
  color: #6b6b6b;
  font-style: italic;
}

.timeline-container {
  background: rgb(247, 250, 252);
  border-radius: 8px;
  padding: 16px;
}

.timeline-controls {
  display: flex;
  flex-wrap: wrap;
  gap: 16px;
  margin-bottom: 20px;
  padding: 16px;
  background: #f8f9fa;
  border-radius: 6px;
  align-items: center;
}

.control-group {
  display: flex;
  align-items: center;
  gap: 8px;
}

.control-group label {
  font-size: 13px;
  color: #333;
  white-space: nowrap;
  margin-right: 4px;
}

.timeline-visualization {
  margin-top: 16px;
  margin-bottom: 16px;
  min-height: 300px;
  width: 100%;
  overflow-x: auto;
  background: rgb(247, 250, 252);
  border-radius: 8px;
  padding: 16px;
}

.timeline-visualization :deep(.vis-timeline) {
  color: #1a1a1a;
  background-color: rgb(247, 250, 252);
}

.timeline-visualization :deep(.vis-label) {
  color: #1a1a1a !important;
  background-color: rgb(247, 250, 252) !important;
}

.timeline-visualization :deep(.vis-item-content) {
  color: #1a1a1a !important;
}

.timeline-visualization :deep(.vis-item.vis-selected .vis-item-content) {
  color: #1a1a1a !important;
}

.timeline-visualization :deep(.vis-time-axis .vis-text) {
  color: #1a1a1a !important;
  fill: #1a1a1a !important;
}

.timeline-visualization :deep(.vis-time-axis .vis-text.vis-major) {
  color: #1a1a1a !important;
  fill: #1a1a1a !important;
  font-weight: 600;
}

.timeline-visualization :deep(.vis-time-axis .vis-text.vis-minor) {
  color: #1a1a1a !important;
  fill: #1a1a1a !important;
}

.timeline-visualization :deep(.vis-current-time) {
  background-color: #ff0000;
  width: 2px;
}

.timeline-visualization :deep(.vis-panel.vis-left) {
  background-color: rgb(247, 250, 252);
  color: #1a1a1a;
}

.timeline-visualization :deep(.vis-panel.vis-center) {
  background-color: rgb(247, 250, 252);
}

.timeline-visualization :deep(.vis-panel.vis-right) {
  background-color: rgb(247, 250, 252);
}

.timeline-visualization :deep(.vis-item) {
  color: #1a1a1a;
}

.timeline-visualization :deep(.vis-item .vis-item-content) {
  color: #1a1a1a !important;
}

/* AFK status: gray background with dark gray/nearly black text */
.timeline-visualization :deep(.vis-item.timeline-item-afk .vis-item-content) {
  color: #1a1a1a !important;
}

/* Not AFK status: green background with white text */
.timeline-visualization :deep(.vis-item.timeline-item-not-afk .vis-item-content) {
  color: #ffffff !important;
}

/* Window activity: green background with white text */
.timeline-visualization :deep(.vis-item.timeline-item-window .vis-item-content) {
  color: #ffffff !important;
}

.no-timeline-data {
  text-align: center;
  padding: 40px;
  color: #333;
  font-style: italic;
}
</style>

