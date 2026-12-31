<script setup lang="ts">
import { ref } from 'vue'
import { PersonOutline } from '@vicons/ionicons5'
import { NButton, NIcon, NModal } from 'naive-ui'

defineProps<{ compact?: boolean }>()

const infoOpen = ref(false)

// 本地模式：无账号体系，点击仅展示本地模式说明。
function openInfo() {
  infoOpen.value = true
}
</script>

<template>
  <button
    type="button"
    class="account-btn"
    :class="{ compact }"
    title="本地模式 · 数据仅保存在本机"
    @click="openInfo"
  >
    <span class="avatar guest">
      <NIcon :size="18"><PersonOutline /></NIcon>
    </span>
    <span v-if="!compact" class="account-name">
      <span class="account-name-text">本地模式</span>
    </span>
  </button>

  <NModal v-model:show="infoOpen" :auto-focus="false" :trap-focus="false" :z-index="4200">
    <div class="info-card">
      <button type="button" class="info-close" @click="infoOpen = false">×</button>
      <h2>本地模式</h2>
      <p class="info-desc">
        当前为纯本地使用版本，无需登录账号。数据库连接、Redis、SSH、API 调试等所有数据均保存在本机，
        连接数量与内网穿透隧道数量不设上限。
      </p>
      <NButton size="large" type="primary" block @click="infoOpen = false">知道了</NButton>
    </div>
  </NModal>
</template>

<style scoped>
.account-btn {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  border: 0;
  background: transparent;
  padding: 4px;
  cursor: pointer;
  border-radius: 10px;
  color: inherit;
}

.account-btn.compact {
  width: 40px;
  height: 40px;
  justify-content: center;
  padding: 0;
}

.account-btn:hover {
  background: var(--xb-primary-soft);
}

.avatar {
  width: 26px;
  height: 26px;
  border-radius: 50%;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: var(--xb-primary-soft);
  color: var(--xb-text-muted);
  font-size: 12px;
  font-weight: 700;
  flex-shrink: 0;
}

.account-name {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}

.account-name-text {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.info-card {
  position: relative;
  width: min(420px, 92vw);
  padding: 26px 28px 22px;
  border-radius: 14px;
  background: var(--xb-surface);
  color: var(--xb-text);
  box-shadow: var(--xb-shadow-lg);
}

.info-card h2 {
  margin: 0 0 12px;
  font-size: 17px;
  font-weight: 700;
}

.info-desc {
  margin: 0 0 20px;
  font-size: 13px;
  line-height: 1.75;
  color: var(--xb-text-secondary);
}

.info-close {
  position: absolute;
  top: 10px;
  right: 14px;
  border: 0;
  background: none;
  font-size: 22px;
  color: var(--xb-text-muted);
  cursor: pointer;
}
</style>
