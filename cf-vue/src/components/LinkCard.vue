<template>
  <div class="link-card">
    <div class="link-content">
      <h3>
        <a :href="link.url" target="_blank" rel="noopener noreferrer">
          {{ link.title || link.url }}
        </a>
      </h3>
      <p class="url">{{ link.url }}</p>
      <p class="meta">
        <span v-if="link.username">分享者: {{ link.username }}</span>
        <span>{{ formatDate(link.created_at) }}</span>
      </p>
    </div>
    <button v-if="canDelete" class="delete-btn" @click="$emit('delete', link.id)">
      删除
    </button>
  </div>
</template>

<script setup lang="ts">
import type { Link } from '@/stores/links'

defineProps<{
  link: Link
  canDelete: boolean
}>()

defineEmits<{
  delete: [id: string]
}>()

function formatDate(dateStr: string): string {
  const date = new Date(dateStr)
  return date.toLocaleDateString('zh-CN', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
  })
}
</script>

<style scoped>
.link-card {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 1rem;
  border: 1px solid #e0e0e0;
  border-radius: 8px;
  background: white;
}

.link-content {
  flex: 1;
  min-width: 0;
}

h3 {
  margin: 0 0 0.5rem;
  font-size: 1.1rem;
}

h3 a {
  color: #2c3e50;
  text-decoration: none;
}

h3 a:hover {
  color: #42b883;
}

.url {
  margin: 0 0 0.5rem;
  font-size: 0.9rem;
  color: #666;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.meta {
  margin: 0;
  font-size: 0.8rem;
  color: #999;
  display: flex;
  gap: 1rem;
}

.delete-btn {
  padding: 0.5rem 1rem;
  background: #dc3545;
  color: white;
  border: none;
  border-radius: 4px;
  cursor: pointer;
  margin-left: 1rem;
}

.delete-btn:hover {
  background: #c82333;
}
</style>