<template>
  <div class="user-activity">
    <div class="page-header">
      <button @click="$router.back()" class="btn btn-back">
        ← Back to Dashboard
      </button>
    </div>

    <div v-if="loading" class="loading-state">
      <div class="spinner"></div>
      <p>Loading user activity...</p>
    </div>

    <div v-else-if="error" class="error-state">
      <p>Error loading user activity: {{ error }}</p>
      <button @click="loadUserActivity" class="btn btn-primary">Retry</button>
    </div>

    <div v-else-if="userActivity">
      <!-- User Information Header -->
      <div class="user-info-card">
        <div class="user-avatar">{{ userInitials }}</div>
        <div class="user-details">
          <h1>{{ userActivity.name }}</h1>
          <p class="user-email">{{ userActivity.email }}</p>
          <div class="user-meta">
            <span v-if="userActivity.department" class="meta-item">
              🏢 {{ userActivity.department }}
            </span>
            <span v-if="userActivity.ip_address" class="meta-item">
              🌐 {{ userActivity.ip_address }}
            </span>
            <span v-if="userActivity.last_active" class="meta-item">
              🕒 Last active: {{ formatDate(userActivity.last_active) }}
            </span>
            <span :class="['status-badge', userActivity.is_active ? 'active' : 'inactive']">
              {{ userActivity.is_active ? 'Active' : 'Inactive' }}
            </span>
          </div>
        </div>
      </div>

      <!-- Activity Statistics -->
      <div class="stats-grid">
        <div class="stat-card">
          <div class="stat-icon">📊</div>
          <div class="stat-content">
            <div class="stat-value">{{ userActivity.total_events || 0 }}</div>
            <div class="stat-label">Total Events</div>
          </div>
        </div>

        <div class="stat-card">
          <div class="stat-icon">🗂️</div>
          <div class="stat-content">
            <div class="stat-value">{{ userActivity.buckets?.length || 0 }}</div>
            <div class="stat-label">Active Buckets</div>
          </div>
        </div>

        <div class="stat-card" v-if="!loadingEvents">
          <div class="stat-icon">🔴</div>
          <div class="stat-content">
            <div class="stat-value">{{ afkEvents.length }}</div>
            <div class="stat-label">AFK Events</div>
          </div>
        </div>

        <div class="stat-card" v-if="!loadingEvents">
          <div class="stat-icon">🖥️</div>
          <div class="stat-content">
            <div class="stat-value">{{ windowEvents.length }}</div>
            <div class="stat-label">Window Events</div>
          </div>
        </div>
      </div>

      <!-- Buckets List -->
      <div class="buckets-section">
        <h3>User Buckets</h3>
        <div v-if="userActivity.buckets && userActivity.buckets.length > 0" class="buckets-list">
          <div v-for="bucket in userActivity.buckets" :key="bucket" class="bucket-item">
            <div class="bucket-icon">📦</div>
            <div class="bucket-name">{{ formatBucketName(bucket) }}</div>
            <button @click="viewBucket(bucket)" class="btn btn-sm btn-outline">View</button>
          </div>
        </div>
        <div v-else class="no-data">
          <p>No buckets found for this user</p>
        </div>
      </div>

      <!-- Export Section -->
      <div class="export-section">
        <h3>Export Data</h3>
        <p>Download this user's activity data in JSON format</p>
        <button @click="exportUserData" class="btn btn-primary">
          📥 Export User Data
        </button>
      </div>
    </div>
  </div>
</template>

<script lang="ts">
import { defineComponent } from 'vue';
import moment from 'moment';
import { useAdminStore } from '../stores/admin';

// Helper functions defined outside the component
function getDefaultStartDate(): string {
  const date = new Date();
  date.setDate(date.getDate() - 7); // 7 days ago
  return date.toISOString().split('T')[0];
}

function getDefaultEndDate(): string {
  return new Date().toISOString().split('T')[0];
}

export default defineComponent({
  name: 'UserActivity',
  data() {
    return {
      userActivity: null as any,
      loading: true,
      loadingEvents: false,
      error: '',
      startDate: getDefaultStartDate(),
      endDate: getDefaultEndDate(),
      selectedHours: null as number | null,
      afkEvents: [] as any[],
      windowEvents: [] as any[],
      showTimeline: true,
      showAFK: true,
      showWindow: true,
    };
  },
  setup() {
    const adminStore = useAdminStore();
    return { adminStore };
  },
  computed: {
    userId(): string {
      return this.$route.params.userId as string;
    },
    userInitials(): string {
      if (!this.userActivity || !this.userActivity.name) return '';
      const names = this.userActivity.name.split(' ').filter((n: string) => n && n.length > 0);
      if (names.length === 0) return '';
      return names
        .map((n: string) => n && n.length > 0 ? n[0] : '')
        .filter((char: string) => char)
        .join('')
        .toUpperCase()
        .slice(0, 2);
    },
    timelineEvents(): any[] {
      const allEvents = [...this.afkEvents, ...this.windowEvents];
      return allEvents.sort((a, b) => 
        new Date(a.timestamp).getTime() - new Date(b.timestamp).getTime()
      );
    },
    afkStats(): any {
      if (this.afkEvents.length === 0) return null;
      
      let totalAFKTime = 0;
      let totalActiveTime = 0;
      let longestAFKPeriod = 0;
      
      this.afkEvents.forEach((event: any) => {
        const duration = typeof event.duration === 'number' ? event.duration : parseFloat(event.duration);
        if (event.data.status === 'afk') {
          totalAFKTime += duration;
          if (duration > longestAFKPeriod) {
            longestAFKPeriod = duration;
          }
        } else {
          totalActiveTime += duration;
        }
      });
      
      const totalTime = totalAFKTime + totalActiveTime;
      const afkPercentage = totalTime > 0 ? (totalAFKTime / totalTime) * 100 : 0;
      
      return {
        totalAFKTime,
        totalActiveTime,
        afkPercentage,
        longestAFKPeriod,
      };
    },
    windowStats(): any {
      if (this.windowEvents.length === 0) return null;
      
      const apps = new Set<string>();
      let totalTime = 0;
      
      this.windowEvents.forEach((event: any) => {
        if (event.data.app) {
          apps.add(event.data.app);
        }
        const duration = typeof event.duration === 'number' ? event.duration : parseFloat(event.duration);
        totalTime += duration;
      });
      
      return {
        totalApps: apps.size,
        totalTime,
      };
    },
    topApps(): any[] {
      if (this.windowEvents.length === 0) return [];
      
      const appDurations: Record<string, number> = {};
      let totalDuration = 0;
      
      this.windowEvents.forEach((event: any) => {
        const app = event.data.app || 'Unknown';
        const duration = typeof event.duration === 'number' ? event.duration : parseFloat(event.duration);
        appDurations[app] = (appDurations[app] || 0) + duration;
        totalDuration += duration;
      });
      
      const apps = Object.entries(appDurations)
        .map(([name, duration]) => ({
          name,
          totalDuration: duration,
          percentage: totalDuration > 0 ? (duration / totalDuration) * 100 : 0,
        }))
        .sort((a, b) => b.totalDuration - a.totalDuration)
        .slice(0, 10);
      
      return apps;
    },
    afkBucket(): any {
      if (this.afkEvents.length === 0) return null;
      const userName = this.userActivity?.name || this.userId.split('_').pop() || this.userId;
      return {
        id: `aw-watcher-afk_${this.userId}`,
        label: `${userName} - AFK Status`,
        type: 'afkstatus',
        events: this.afkEvents.map((event: any) => ({
          ...event,
          timestamp: event.timestamp,
          duration: typeof event.duration === 'number' ? event.duration : parseFloat(event.duration),
        })),
      };
    },
    windowBucket(): any {
      if (this.windowEvents.length === 0) return null;
      const userName = this.userActivity?.name || this.userId.split('_').pop() || this.userId;
      return {
        id: `aw-watcher-window_${this.userId}`,
        label: `${userName} - Window Activity`,
        type: 'currentwindow',
        events: this.windowEvents.map((event: any) => ({
          ...event,
          timestamp: event.timestamp,
          duration: typeof event.duration === 'number' ? event.duration : parseFloat(event.duration),
        })),
      };
    },
    timelineBuckets(): any[] {
      const buckets: any[] = [];
      if (this.afkBucket) buckets.push(this.afkBucket);
      if (this.windowBucket) buckets.push(this.windowBucket);
      return buckets;
    },
    queriedInterval(): any[] | null {
      if (this.selectedHours !== null) {
        // Use hours filter
        const end = moment();
        const start = moment().subtract(this.selectedHours, 'hours');
        return [start, end];
      }
      // Use custom date range
      if (!this.startDate || !this.endDate) return null;
      const start = moment(this.startDate + 'T00:00:00Z');
      const end = moment(this.endDate + 'T23:59:59Z');
      return [start, end];
    },
  },
  async mounted() {
    // Check authentication
    if (!this.adminStore.isAuthenticated) {
      this.$router.push('/admin/login');
      return;
    }

    await this.loadAllActivity();
  },
  methods: {
    async loadUserActivity() {
      this.loading = true;
      this.error = '';

      try {
        // Convert YYYY-MM-DD format to RFC3339 format for the API
        const startDateRfc3339 = this.startDate 
          ? new Date(this.startDate + 'T00:00:00Z').toISOString()
          : undefined;
        const endDateRfc3339 = this.endDate
          ? new Date(this.endDate + 'T23:59:59Z').toISOString()
          : undefined;

        this.userActivity = await this.adminStore.fetchUserActivity(
          this.userId,
          startDateRfc3339,
          endDateRfc3339
        );
      } catch (err: any) {
        console.error('Failed to load user activity:', err);
        this.error = err.message || 'Failed to load user activity';
      } finally {
        this.loading = false;
      }
    },

    async loadAllActivity() {
      await this.loadUserActivity();
      await this.loadEvents();
    },

    async loadEvents() {
      this.loadingEvents = true;
      const previousError = this.error;
      this.error = '';

      try {
        let startDateRfc3339: string | undefined;
        let endDateRfc3339: string | undefined;

        if (this.selectedHours !== null) {
          // Use hours filter
          const end = new Date();
          const start = new Date(end.getTime() - this.selectedHours * 60 * 60 * 1000);
          startDateRfc3339 = start.toISOString();
          endDateRfc3339 = end.toISOString();
        } else {
          // Use custom date range
          startDateRfc3339 = this.startDate 
            ? new Date(this.startDate + 'T00:00:00Z').toISOString()
            : undefined;
          endDateRfc3339 = this.endDate
            ? new Date(this.endDate + 'T23:59:59Z').toISOString()
            : undefined;
        }

        // Load AFK and window events in parallel
        const [afkEvents, windowEvents] = await Promise.all([
          this.adminStore.fetchUserAFKEvents(this.userId, startDateRfc3339, endDateRfc3339).catch((err: any) => {
            console.error('Failed to load AFK events:', err);
            return [];
          }),
          this.adminStore.fetchUserWindowEvents(this.userId, startDateRfc3339, endDateRfc3339).catch((err: any) => {
            console.error('Failed to load window events:', err);
            return [];
          }),
        ]);

        this.afkEvents = Array.isArray(afkEvents) ? afkEvents : [];
        this.windowEvents = Array.isArray(windowEvents) ? windowEvents : [];
      } catch (err: any) {
        console.error('Failed to load events:', err);
        // Don't overwrite existing error if it's more important
        if (!previousError) {
          this.error = err.message || 'Failed to load events';
        }
      } finally {
        this.loadingEvents = false;
      }
    },

    isAFKEvent(event: any): boolean {
      return event.data && (event.data.status === 'afk' || event.data.status === 'not-afk');
    },

    isWindowEvent(event: any): boolean {
      return event.data && (event.data.app !== undefined || event.data.title !== undefined);
    },

    getEventTypeClass(event: any): string {
      if (this.isAFKEvent(event)) {
        return event.data.status === 'afk' ? 'event-afk' : 'event-active';
      }
      if (this.isWindowEvent(event)) {
        return 'event-window';
      }
      return 'event-unknown';
    },

    getEventTypeLabel(event: any): string {
      if (this.isAFKEvent(event)) {
        return event.data.status === 'afk' ? 'AFK' : 'Active';
      }
      if (this.isWindowEvent(event)) {
        return 'Window';
      }
      return 'Event';
    },

    formatDuration(seconds: number | string): string {
      let secs: number;
      if (typeof seconds === 'string') {
        secs = parseFloat(seconds);
      } else {
        secs = seconds || 0;
      }
      
      if (!secs || secs === 0 || isNaN(secs)) return '0s';
      
      const hours = Math.floor(secs / 3600);
      const minutes = Math.floor((secs % 3600) / 60);
      const remainingSecs = Math.floor(secs % 60);
      
      if (hours > 0) {
        return `${hours}h ${minutes}m`;
      } else if (minutes > 0) {
        return `${minutes}m ${remainingSecs}s`;
      } else {
        return `${remainingSecs}s`;
      }
    },

    formatTime(timestamp: string): string {
      const date = new Date(timestamp);
      return date.toLocaleString();
    },

    formatDate(dateString: string | null): string {
      if (!dateString) return 'Never';

      const date = new Date(dateString);
      return date.toLocaleString();
    },

    formatBucketName(bucketId: string): string {
      // Extract user name from bucket ID (format: aw-watcher-{type}_{userId})
      const userName = this.userActivity?.name || bucketId.split('_').pop() || 'Unknown';
      
      if (bucketId.startsWith('aw-watcher-afk_')) {
        return `${userName} - AFK Status`;
      } else if (bucketId.startsWith('aw-watcher-window_')) {
        return `${userName} - Window Activity`;
      }
      
      // Fallback: return the bucket ID if it doesn't match known patterns
      return bucketId;
    },

    viewBucket(bucketId: string) {
      // Navigate to the bucket view
      this.$router.push(`/buckets/${bucketId}`);
    },

    exportUserData() {
      if (!this.userActivity) return;

      // Create JSON data
      const data = JSON.stringify(this.userActivity, null, 2);
      const blob = new Blob([data], { type: 'application/json' });
      const url = URL.createObjectURL(blob);

      // Create download link
      const link = document.createElement('a');
      link.href = url;
      link.download = `user_activity_${this.userId}_${Date.now()}.json`;
      document.body.appendChild(link);
      link.click();
      document.body.removeChild(link);

      // Clean up
      URL.revokeObjectURL(url);
    },

    setHoursFilter(hours: number | null) {
      this.selectedHours = hours;
      if (hours !== null) {
        // Automatically reload events when hours filter is selected
        this.loadAllActivity();
      }
    },
  },
});
</script>

<style scoped>
.user-activity {
  padding: 30px;
  max-width: 1200px;
  margin: 0 auto;
}

.page-header {
  margin-bottom: 24px;
}

.btn-back {
  background: transparent;
  border: 1px solid #ddd;
  color: #333;
  padding: 8px 16px;
  border-radius: 6px;
  font-size: 14px;
  cursor: pointer;
  transition: all 0.2s;
}

.btn-back:hover {
  background: #f8f8f8;
}

.user-info-card {
  background: white;
  border-radius: 10px;
  padding: 32px;
  margin-bottom: 24px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
  display: flex;
  align-items: center;
  gap: 24px;
}

.user-avatar {
  width: 80px;
  height: 80px;
  border-radius: 50%;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 32px;
  font-weight: 700;
  flex-shrink: 0;
}

.user-details {
  flex: 1;
}

.user-details h1 {
  margin: 0 0 8px 0;
  font-size: 28px;
  color: #333;
}

.user-email {
  color: #333;
  margin: 0 0 12px 0;
}

.user-meta {
  display: flex;
  gap: 16px;
  flex-wrap: wrap;
  align-items: center;
}

.meta-item {
  font-size: 14px;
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

.stats-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
  gap: 20px;
  margin-bottom: 32px;
}

.stat-card {
  background: white;
  border-radius: 10px;
  padding: 24px;
  display: flex;
  align-items: center;
  gap: 16px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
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

.buckets-section,
.export-section {
  background: white;
  border-radius: 10px;
  padding: 24px;
  margin-bottom: 24px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
}

.buckets-section h3,
.export-section h3 {
  margin: 0 0 16px 0;
  font-size: 20px;
  color: #333;
}

.filter-controls {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.quick-filters {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.quick-filters label {
  font-size: 14px;
  color: #333;
  font-weight: 600;
  margin-right: 8px;
}

.date-inputs {
  display: flex;
  gap: 16px;
  align-items: flex-end;
}

.input-group {
  flex: 1;
}

.input-group label {
  display: block;
  margin-bottom: 8px;
  font-size: 14px;
  color: #333;
  font-weight: 600;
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
  color: #6b6b6b;
}

.buckets-list {
  display: grid;
  gap: 12px;
}

.bucket-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 16px;
  border: 1px solid #eee;
  border-radius: 8px;
  transition: all 0.2s;
}

.bucket-item:hover {
  background: #f8f8f8;
  border-color: #ddd;
}

.bucket-icon {
  font-size: 24px;
}

.bucket-name {
  flex: 1;
  font-family: monospace;
  font-size: 14px;
  color: #333;
}

.btn {
  padding: 10px 20px;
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

.btn-sm {
  padding: 6px 12px;
  font-size: 13px;
}

.btn-outline {
  background: transparent;
  border: 1px solid #ddd;
  color: #333;
}

.btn-outline:hover {
  background: #f8f8f8;
}

.export-section p {
  color: #333;
  margin-bottom: 16px;
}

.loading-state,
.error-state,
.no-data {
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

.section-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 16px;
}

.section-header h3 {
  margin: 0;
  font-size: 20px;
  color: #333;
}

.btn-toggle {
  background: transparent;
  border: none;
  font-size: 16px;
  cursor: pointer;
  color: #333;
  padding: 4px 8px;
}

.btn-toggle:hover {
  color: #333;
}

.loading-events {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 20px;
  color: #333;
}

.spinner-small {
  width: 20px;
  height: 20px;
  border: 2px solid #f3f3f3;
  border-top: 2px solid #667eea;
  border-radius: 50%;
  animation: spin 1s linear infinite;
}

.timeline-container {
  margin-top: 16px;
  margin-bottom: 16px;
  min-height: 300px;
  width: 100%;
  overflow-x: auto;
  background: white;
  border-radius: 8px;
  padding: 16px;
}

.timeline-container :deep(.vis-timeline) {
  color: #333;
  background-color: white;
}

.timeline-container :deep(.vis-label) {
  color: #333 !important;
  background-color: white !important;
}

.timeline-container :deep(.vis-item-content) {
  color: #333 !important;
}

.timeline-container :deep(.vis-item.vis-selected .vis-item-content) {
  color: #333 !important;
}

.timeline-container :deep(.vis-time-axis .vis-text) {
  color: #333 !important;
  fill: #333 !important;
}

.timeline-container :deep(.vis-time-axis .vis-text.vis-major) {
  color: #333 !important;
  fill: #333 !important;
  font-weight: 600;
}

.timeline-container :deep(.vis-time-axis .vis-text.vis-minor) {
  color: #333 !important;
  fill: #333 !important;
}

.timeline-container :deep(.vis-current-time) {
  background-color: #ff0000;
  width: 2px;
}

.timeline-container :deep(.vis-panel.vis-left) {
  background-color: white;
  color: #333;
}

.timeline-container :deep(.vis-panel.vis-center) {
  background-color: white;
}

.timeline-container :deep(.vis-panel.vis-right) {
  background-color: white;
}

.timeline-container :deep(.vis-item) {
  color: #333;
}

.timeline-container :deep(.vis-item .vis-item-content) {
  color: #333 !important;
}

/* AFK status: gray background with dark gray/nearly black text */
.timeline-container :deep(.vis-item.timeline-item-afk .vis-item-content) {
  color: #1a1a1a !important;
}

/* Not AFK status: green background with white text */
.timeline-container :deep(.vis-item.timeline-item-not-afk .vis-item-content) {
  color: #ffffff !important;
}

/* Window activity: green background with white text */
.timeline-container :deep(.vis-item.timeline-item-window .vis-item-content) {
  color: #ffffff !important;
}

.afk-status {
  display: flex;
  align-items: center;
  gap: 8px;
}

.afk-status.afk {
  color: #dc3545;
}

.afk-status.not-afk {
  color: #28a745;
}

.duration {
  color: #333;
  font-size: 13px;
}

.window-info {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  align-items: center;
}

.afk-stats-grid,
.window-stats-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
  gap: 16px;
  margin-bottom: 24px;
}

.afk-timeline h4,
.window-timeline h4,
.top-apps h4,
.window-events-list h4 {
  margin: 0 0 16px 0;
  font-size: 16px;
  color: #333;
}

.afk-events-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.afk-event-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px;
  background: #f8f9fa;
  border-radius: 6px;
  border-left: 4px solid #e0e0e0;
}

.afk-event-item.afk {
  border-left-color: #dc3545;
}

.afk-event-item.not-afk {
  border-left-color: #28a745;
}

.afk-status-indicator {
  width: 12px;
  height: 12px;
  border-radius: 50%;
  flex-shrink: 0;
}

.afk-event-item.afk .afk-status-indicator {
  background: #dc3545;
}

.afk-event-item.not-afk .afk-status-indicator {
  background: #28a745;
}

.afk-event-details {
  display: flex;
  gap: 12px;
  align-items: center;
  flex-wrap: wrap;
}

.afk-status-text {
  font-weight: 600;
  min-width: 60px;
}

.afk-time,
.afk-duration {
  font-size: 13px;
  color: #333;
}

.apps-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
  margin-bottom: 24px;
}

.app-item {
  padding: 12px;
  background: #f8f9fa;
  border-radius: 6px;
}

.app-name {
  font-weight: 600;
  margin-bottom: 8px;
  color: #333;
}

.app-stats {
  display: flex;
  gap: 8px;
  align-items: center;
  margin-bottom: 8px;
  font-size: 14px;
}

.app-duration {
  font-weight: 600;
  color: #333;
}

.app-percentage {
  color: #333;
  font-size: 13px;
}

.app-bar {
  height: 6px;
  background: #e0e0e0;
  border-radius: 3px;
  overflow: hidden;
}

.app-bar-fill {
  height: 100%;
  background: #667eea;
  transition: width 0.3s ease;
}

.events-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  max-height: 400px;
  overflow-y: auto;
}

.window-event-item {
  padding: 12px;
  background: #f8f9fa;
  border-radius: 6px;
  border-left: 4px solid #007bff;
}

.event-app {
  font-weight: 600;
  color: #333;
  margin-bottom: 4px;
}

.event-title {
  color: #333;
  font-size: 14px;
  margin-bottom: 4px;
}

.event-meta {
  display: flex;
  gap: 12px;
  font-size: 13px;
  color: #333;
}

.btn:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}
</style>

