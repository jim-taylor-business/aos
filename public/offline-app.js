import init, { mount_offline_app } from "/pkg/aos.js";

init("/pkg/aos.wasm")
  .then(() => mount_offline_app())
  .catch((error) => {
    console.error("Could not start AOS in offline mode:", error);
  });
