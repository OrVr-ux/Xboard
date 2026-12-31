<script setup lang="ts">
import { computed, ref } from 'vue'
import { NButton, NIcon, NModal } from 'naive-ui'
import { PersonOutline } from '@vicons/ionicons5'

const props = defineProps<{ show: boolean }>()
const emit = defineEmits<{ 'update:show': [boolean] }>()

const infoOpen = computed({
  get: () => props.show,
  set: (v: boolean) => emit('update:show', v),
})

const version = ref('2.3.2')
</script>

<template>
  <NModal v-model:show="infoOpen" :auto-focus="false" :trap-focus="false" :z-index="4200">
    <div class="local-card">
      <button type="button" class="local-close" @click="infoOpen = false">×</button>
      <div class="local-head">
        <span class="local-avatar">
          <NIcon :size="26"><PersonOutline /></NIcon>
        </span>
        <div>
          <h2>本地模式</h2>
          <p>Xboard v{{ version }} · 无需登录</p>
        </div>
      </div>

      <div class="local-body">
        <div class="local-item">
          <strong>连接数量</strong>
          <p>数据库、Redis、SSH 等连接数量不设上限，可无限新建。</p>
        </div>
        <div class="local-item">
          <strong>内网穿透</strong>
          <p>隧道数量不设上限。</p>
        </div>
        <div class="local-item">
          <strong>数据存储</strong>
          <p>所有连接配置、笔记与配置均保存在本机，不会上传到任何服务器。</p>
        </div>
        <div class="local-item">
          <strong>账号与会员</strong>
          <p>已移除登录、注册与会员购买入口，无需联网账号即可使用全部本地功能。</p>
        </div>
      </div>

      <NButton size="large" type="primary" block @click="infoOpen = false">知道了</NButton>
    </div>
  </NModal>
</template>

<style scoped>
.local-card {
  position: relative;
  width: min(460px, 92vw);
  padding: 24px 26px 22px;
  border-radius: 14px;
  background: var(--xb-surface);
  color: var(--xb-text);
  box-shadow: var(--xb-shadow-lg);
}

.local-head {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 18px;
}

.local-avatar {
  width: 44px;
  height: 44px;
  border-radius: 12px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: var(--xb-primary-soft);
  color: var(--xb-primary);
  flex-shrink: 0;
}

.local-head h2 {
  margin: 0;
  font-size: 17px;
  font-weight: 700;
}

.local-head p {
  margin: 2px 0 0;
  font-size: 12px;
  color: var(--xb-text-muted);
}

.local-body {
  display: grid;
  gap: 12px;
  margin-bottom: 20px;
}

.local-item {
  padding: 10px 12px;
  border-radius: 10px;
  background: var(--xb-surface-muted, rgba(127, 127, 127, 0.06));
}

.local-item strong {
  display: block;
  margin-bottom: 4px;
  font-size: 13px;
  font-weight: 650;
}

.local-item p {
  margin: 0;
  font-size: 12.5px;
  line-height: 1.7;
  color: var(--xb-text-secondary);
}

.local-close {
  position: absolute;
  top: 12px;
  right: 16px;
  border: 0;
  background: none;
  font-size: 22px;
  line-height: 1;
  color: var(--xb-text-muted);
  cursor: pointer;
}
</style>
