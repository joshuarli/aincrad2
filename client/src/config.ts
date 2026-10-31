const params = new URLSearchParams(window.location.search);

export const realm = params.get("realm") ?? import.meta.env.VITE_A2_REALM ?? "tolbana-mvp";
export const profile = params.get("profile") ?? import.meta.env.VITE_A2_PROFILE ?? "mvp-kirito";
