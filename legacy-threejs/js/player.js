import * as THREE from 'three';
import { getTerrainHeight, isWalkable } from './world.js';
import { audio } from './audio.js';

export class PlayerController {
  constructor(camera, domElement, interactables, state, uiHooks) {
    this.camera = camera;
    this.domElement = domElement;
    this.interactables = interactables;
    this.state = state;
    this.uiHooks = uiHooks;

    this.pos = new THREE.Vector3(0, getTerrainHeight(0, 35.0, state) + 1.75, 35.0);
    this.yaw = 0.0; // 0 faces -Z (North toward Central Plaza)
    this.pitch = 0.03;

    this.keys = new Set();
    this.isLocked = false;
    this.isDragging = false;
    this.dragMoved = false;
    this.lastPointer = { x: 0, y: 0 };
    this.pointerNDC = new THREE.Vector2(0, 0);

    this.raycaster = new THREE.Raycaster();
    this.raycaster.far = 7.2;
    this.hovered = null;
    this.savedEmissive = null;

    this.bobTimer = 0;
    this.stepAccum = 0;
    this.eyeHeight = 1.75;

    this.camera.rotation.order = 'YXZ';
    this.syncCamera();
    this.bindEvents();
  }

  reset() {
    this.pos.set(0, getTerrainHeight(0, 35.0, this.state) + this.eyeHeight, 35.0);
    this.yaw = 0.0;
    this.pitch = 0.03;
    this.keys.clear();
    this.syncCamera();
  }

  teleport(x, z, yaw = this.yaw, pitch = this.pitch) {
    this.pos.set(x, getTerrainHeight(x, z, this.state) + this.eyeHeight, z);
    this.yaw = yaw;
    this.pitch = pitch;
    this.syncCamera();
  }

  bindEvents() {
    window.addEventListener('keydown', (e) => {
      this.keys.add(e.code);
      if (e.code === 'KeyE' && this.canControl()) {
        this.tryInteract();
      }
    });
    window.addEventListener('keyup', (e) => {
      this.keys.delete(e.code);
    });

    document.addEventListener('pointerlockchange', () => {
      this.isLocked = document.pointerLockElement === this.domElement;
      if (this.isLocked) {
        this.pointerNDC.set(0, 0);
      }
    });

    this.domElement.addEventListener('mousedown', (e) => {
      if (!this.canControl() || e.button !== 0) return;
      audio.unlock();
      if (this.isLocked) {
        this.tryInteract();
        return;
      }
      this.isDragging = true;
      this.dragMoved = false;
      this.lastPointer.x = e.clientX;
      this.lastPointer.y = e.clientY;
    });

    window.addEventListener('mouseup', (e) => {
      if (!this.isDragging) return;
      this.isDragging = false;
      if (!this.canControl()) return;
      if (!this.dragMoved) {
        // Click without drag: interact if hovering something, otherwise request pointer lock
        const hit = this.tryInteract();
        if (!hit && this.domElement.requestPointerLock) {
          try {
            const p = this.domElement.requestPointerLock();
            if (p && p.catch) p.catch(() => {});
          } catch (_) {
            // Pointer lock may be blocked in some contexts; drag-look remains active
          }
        }
      }
    });

    window.addEventListener('mousemove', (e) => {
      if (!this.canControl()) return;
      if (this.isLocked) {
        this.yaw -= e.movementX * 0.0022;
        this.pitch = Math.max(-1.2, Math.min(1.2, this.pitch - e.movementY * 0.0022));
        this.pointerNDC.set(0, 0);
      } else {
        const rect = this.domElement.getBoundingClientRect();
        this.pointerNDC.x = ((e.clientX - rect.left) / rect.width) * 2 - 1;
        this.pointerNDC.y = -((e.clientY - rect.top) / rect.height) * 2 + 1;
        if (this.isDragging) {
          const dx = e.clientX - this.lastPointer.x;
          const dy = e.clientY - this.lastPointer.y;
          if (Math.hypot(dx, dy) > 3) this.dragMoved = true;
          this.yaw -= dx * 0.0045;
          this.pitch = Math.max(-1.2, Math.min(1.2, this.pitch - dy * 0.0045));
          this.lastPointer.x = e.clientX;
          this.lastPointer.y = e.clientY;
        }
      }
    });
  }

  canControl() {
    return this.state.started && !this.state.modalOpen;
  }

  clearHover() {
    if (this.hovered && this.savedEmissive && this.hovered.highlightTarget?.material?.emissive) {
      this.hovered.highlightTarget.material.emissive.copy(this.savedEmissive.color);
      this.hovered.highlightTarget.material.emissiveIntensity = this.savedEmissive.intensity;
    }
    this.hovered = null;
    this.savedEmissive = null;
    this.uiHooks.setHoverTooltip(null);
  }

  tryInteract() {
    if (this.hovered && typeof this.hovered.onInteract === 'function') {
      this.hovered.onInteract();
      // Refresh tooltip immediately
      this.uiHooks.setHoverTooltip(this.hovered);
      return true;
    }
    return false;
  }

  updateRaycast() {
    if (!this.canControl()) {
      this.clearHover();
      return;
    }
    const ndc = this.isLocked ? new THREE.Vector2(0, 0) : this.pointerNDC;
    this.raycaster.setFromCamera(ndc, this.camera);
    const hits = this.raycaster.intersectObjects(this.interactables, false);
    const found = hits.length > 0 ? hits[0].object.userData.interactable : null;

    if (found !== this.hovered) {
      this.clearHover();
      if (found) {
        this.hovered = found;
        const mat = found.highlightTarget?.material;
        if (mat && mat.emissive) {
          this.savedEmissive = { color: mat.emissive.clone(), intensity: mat.emissiveIntensity ?? 0 };
          mat.emissive.lerp(new THREE.Color(0xffe08a), 0.55);
          mat.emissiveIntensity = Math.max(0.65, this.savedEmissive.intensity + 0.55);
        }
        this.uiHooks.setHoverTooltip(found);
      }
    }
  }

  syncCamera(bobOffset = 0) {
    this.camera.position.set(this.pos.x, this.pos.y + bobOffset, this.pos.z);
    this.camera.rotation.y = this.yaw;
    this.camera.rotation.x = this.pitch;
  }

  update(dt) {
    let bobOffset = 0;

    if (this.canControl()) {
      // Smooth arrow-key yaw turning
      if (this.keys.has('ArrowLeft')) this.yaw += 1.85 * dt;
      if (this.keys.has('ArrowRight')) this.yaw -= 1.85 * dt;

      let fwd = 0;
      let strafe = 0;
      if (this.keys.has('KeyW') || this.keys.has('ArrowUp')) fwd += 1;
      if (this.keys.has('KeyS') || this.keys.has('ArrowDown')) fwd -= 1;
      if (this.keys.has('KeyD')) strafe += 1;
      if (this.keys.has('KeyA')) strafe -= 1;

      if (fwd !== 0 || strafe !== 0) {
        const len = Math.hypot(fwd, strafe);
        fwd /= len;
        strafe /= len;
        const speed = this.keys.has('ShiftLeft') || this.keys.has('ShiftRight') ? 9.4 : 6.0;
        const sinY = Math.sin(this.yaw);
        const cosY = Math.cos(this.yaw);
        const dx = (-sinY * fwd + cosY * strafe) * speed * dt;
        const dz = (-cosY * fwd - sinY * strafe) * speed * dt;

        // Sliding collision check per axis
        if (isWalkable(this.pos.x + dx, this.pos.z, this.state)) {
          this.pos.x += dx;
        }
        if (isWalkable(this.pos.x, this.pos.z + dz, this.state)) {
          this.pos.z += dz;
        }

        // Head-bob & footsteps
        this.bobTimer += dt * (speed > 7 ? 12 : 8.5);
        bobOffset = Math.sin(this.bobTimer) * 0.065;
        this.stepAccum += dt * speed;
        if (this.stepAccum > 2.45) {
          this.stepAccum = 0;
          audio.playFootstep();
        }
      }

      // Smoothly follow authoritative terrain height
      const targetY = getTerrainHeight(this.pos.x, this.pos.z, this.state) + this.eyeHeight;
      this.pos.y += (targetY - this.pos.y) * Math.min(1, dt * 12);
    }

    this.syncCamera(bobOffset);
    this.updateRaycast();
  }
}
