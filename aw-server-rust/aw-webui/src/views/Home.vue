<template lang="pug">
div
  h3 Download ActivityWatch
  div.row.mt-4
    div.col-md-4.text-center
      h4 Windows
      b-button(size="lg" variant="primary" @click="downloadWatchers('windows')" :disabled="!isAdminAuthenticated")
        | Download for Windows
    div.col-md-4.text-center
      h4 Linux
      b-button(size="lg" variant="primary" @click="downloadWatchers('linux')" :disabled="!isAdminAuthenticated")
        | Download for Linux
    div.col-md-4.text-center
      h4 macOS
      b-button(size="lg" variant="primary" @click="downloadWatchers('macos')" :disabled="!isAdminAuthenticated")
        | Download for macOS
  div.row.mt-3(v-if="!isAdminAuthenticated")
    div.col-12.text-center
      p.text-muted
        | Admin authentication required. 
        a(href="#" @click.prevent="$router.push('/admin/login')") Please login
        |  to download installer files.
</template>

<script lang="ts">
import { defineComponent } from 'vue';
import { useAdminStore } from '../stores/admin';

export default defineComponent({
  name: 'Home',
  setup() {
    const adminStore = useAdminStore();
    return { adminStore };
  },
  computed: {
    isAdminAuthenticated(): boolean {
      return this.adminStore.isAuthenticated;
    },
  },
  methods: {
    async downloadWatchers(platform: string) {
      if (!this.adminStore.isAuthenticated) {
        alert('Please login as admin to download installer files.');
        this.$router.push('/admin/login');
        return;
      }

      try {
        await this.adminStore.downloadWatchers(platform);
      } catch (err: any) {
        alert(`Failed to download watchers: ${err.message || 'Unknown error'}`);
      }
    },
  },
});
</script>
