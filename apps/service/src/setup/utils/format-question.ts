export const formatQuestion = (question: string, hint?: string) => (hint ? `${question} [${hint}]: ` : `${question}: `);
