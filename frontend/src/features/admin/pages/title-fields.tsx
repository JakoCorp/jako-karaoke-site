import { isValidSlug, MAX_SLUG_LENGTH } from "@/lib/slug";

const MAX_TITLE_LENGTH = 64;

interface TitleFieldsProps {
  title: string;
  slug: string;
  basePath: string;
  onTitleChange: (title: string) => void;
  onSlugChange: (slug: string) => void;
}

/** Title and address inputs. */
export function TitleFields({
  title,
  slug,
  basePath,
  onTitleChange,
  onSlugChange,
}: TitleFieldsProps) {
  return (
    <>
      <div className="form-field">
        <label className="form-label" htmlFor="page-title">
          Title
        </label>
        <input
          id="page-title"
          className="form-input"
          type="text"
          maxLength={MAX_TITLE_LENGTH}
          value={title}
          onChange={(event) => {
            onTitleChange(event.target.value);
          }}
          required
        />
      </div>
      <div className="form-field">
        <label className="form-label" htmlFor="page-slug">
          Address
        </label>
        <input
          id="page-slug"
          className="form-input"
          type="text"
          maxLength={MAX_SLUG_LENGTH}
          value={slug}
          onChange={(event) => {
            onSlugChange(event.target.value);
          }}
          required
        />
        {slug === "" || isValidSlug(slug) ? (
          <p className="form-hint">
            {basePath}/{slug}
          </p>
        ) : (
          <p className="form-error">
            Use lowercase letters and numbers, with single hyphens between words.
          </p>
        )}
      </div>
    </>
  );
}
