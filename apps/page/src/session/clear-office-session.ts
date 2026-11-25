import { SESSION_KEY } from "./const";

export const clearOfficeSession = () => sessionStorage.removeItem(SESSION_KEY);
