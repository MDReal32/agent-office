import { ADMIN_SESSION_KEY } from "./const";

export const clearAdminSession = () => sessionStorage.removeItem(ADMIN_SESSION_KEY);
