const FULL_NAME = /^claude-([a-z]+)-(\d+)(?:-(\d{1,2}))?(?:-\d{8})?$/;

/** A model's full name as people say it, such as `Fable 5.2` for `claude-fable-5-2`. Any other stays as it is. */
export const formatModel = (model: string) => {
  const [, family, major, minor] = FULL_NAME.exec(model) ?? [];
  if (!family) {
    return model;
  }

  return `${family.charAt(0).toUpperCase()}${family.slice(1)} ${[major, minor].filter(Boolean).join(".")}`;
};
