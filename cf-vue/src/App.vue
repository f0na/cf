<script setup lang="ts">
import { onMounted } from 'vue'
import { useAuthStore } from '@/stores/auth'

const authStore = useAuthStore()

onMounted(() => {
  if (authStore.token && !authStore.user) {
    authStore.fetchUser()
  }
})
</script>

<template>
  <header class="header">
    <div class="container">
      <router-link to="/" class="logo">CF 链接分享</router-link>
      <nav class="nav">
        <template v-if="authStore.isLoggedIn">
          <span class="username">{{ authStore.user?.username }}</span>
          <button class="btn-logout" @click="authStore.logout()">退出</button>
        </template>
        <template v-else>
          <router-link to="/login" class="nav-link">登录</router-link>
          <router-link to="/register" class="nav-link">注册</router-link>
        </template>
      </nav>
    </div>
  </header>
  <main class="main">
    <router-view />
  </main>
</template>

<style>
* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

body {
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
  background: #f5f5f5;
  color: #2c3e50;
}

.header {
  background: white;
  border-bottom: 1px solid #e0e0e0;
  padding: 1rem;
}

.container {
  max-width: 800px;
  margin: 0 auto;
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.logo {
  font-size: 1.25rem;
  font-weight: bold;
  color: #42b883;
  text-decoration: none;
}

.nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.nav-link {
  color: #2c3e50;
  text-decoration: none;
}

.nav-link:hover {
  color: #42b883;
}

.username {
  color: #666;
}

.btn-logout {
  padding: 0.5rem 1rem;
  background: #f0f0f0;
  border: none;
  border-radius: 4px;
  cursor: pointer;
}

.btn-logout:hover {
  background: #e0e0e0;
}

.main {
  min-height: calc(100vh - 60px);
}
</style>