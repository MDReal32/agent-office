import { SHARED_ROOM_OF_DEPARTMENT } from "../const";

export const roomOfDepartment = (department: string) => SHARED_ROOM_OF_DEPARTMENT[department] ?? department;
