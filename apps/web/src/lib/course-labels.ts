type Translate = (key: string) => string;

const CATEGORY_KEYS: Record<string, string> = {
  Development: "development",
  Business: "business",
  "Finance & Accounting": "financeAccounting",
  "IT & Software": "itSoftware",
  "Office Productivity": "officeProductivity",
  "Personal Development": "personalDevelopment",
  Design: "design",
  Marketing: "marketing",
  "Health & Fitness": "healthFitness",
  Lifestyle: "lifestyle",
  Music: "music",
  "Teaching & Academics": "teachingAcademics",
};

/** The label of a level, from the "courses" texts. The database holds fixed English values. */
export function levelLabel(t: Translate, level: string): string {
  return t(`levels.${level}`);
}

/** The label of a category, from the "courses" texts. One without a text is shown as stored. */
export function categoryLabel(t: Translate, category: string): string {
  const key = CATEGORY_KEYS[category];
  return key ? t(`categories.${key}`) : category;
}
