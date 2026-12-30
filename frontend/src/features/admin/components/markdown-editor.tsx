import {
  CardsIcon,
  ImageIcon,
  LinkSimpleIcon,
  MegaphoneIcon,
  TableIcon,
} from "@phosphor-icons/react";
import { useDeferredValue, useId, useRef, useState } from "react";

import type { AssetInfo } from "@/api/types";
import { Markdown } from "@/components/markdown/markdown";
import { errorMessage } from "@/lib/error-message";
import { toast } from "@/lib/toast";

import {
  BLOCK_SNIPPET,
  CALLOUT_SNIPPET,
  imageSnippet,
  insertSnippet,
  linkSnippet,
  TABLE_SNIPPET,
  type Snippet,
} from "./markdown-snippets";

const BLOCK_BUTTONS = [
  { label: "Block", icon: CardsIcon, snippet: BLOCK_SNIPPET },
  { label: "Callout", icon: MegaphoneIcon, snippet: CALLOUT_SNIPPET },
  { label: "Table", icon: TableIcon, snippet: TABLE_SNIPPET },
];

interface MarkdownEditorProps {
  label: string;
  value: string;
  maxLength: number;
  /** Images available as `asset:<id>`. */
  images: readonly AssetInfo[];
  canUpload: boolean;
  onChange: (value: string) => void;
  onUploadImage: (file: File) => Promise<AssetInfo>;
}

/** Markdown text area with a live preview and buttons that insert common elements. */
export function MarkdownEditor({
  label,
  value,
  maxLength,
  images,
  canUpload,
  onChange,
  onUploadImage,
}: MarkdownEditorProps) {
  const inputId = useId();
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);
  const [view, setView] = useState<"write" | "preview">("write");
  const previewContent = useDeferredValue(value);

  function insert(createSnippet: (selectedText: string) => Snippet) {
    const textarea = textareaRef.current;
    if (!textarea) return;
    const { value: text, selectionStart, selectionEnd } = textarea;
    const snippet = createSnippet(text.slice(selectionStart, selectionEnd));
    const insertAt = snippet.isBlock ? selectionEnd : selectionStart;
    const edit = insertSnippet(text.slice(0, insertAt), snippet, text.slice(selectionEnd));

    setView("write");
    onChange(edit.value);
    requestAnimationFrame(() => {
      textarea.focus();
      textarea.setSelectionRange(edit.selectionStart, edit.selectionEnd);
    });
  }

  async function uploadImage(file: File) {
    try {
      const image = await onUploadImage(file);
      insert(() => imageSnippet(image.asset_id));
    } catch (error) {
      toast.error("Could not upload image", {
        description: errorMessage(error, "Something went wrong."),
      });
    }
  }

  return (
    <div className="markdown-editor" data-view={view}>
      <div className="markdown-editor-toolbar">
        <label className="mr-auto form-label" htmlFor={inputId}>
          {label}
        </label>
        {BLOCK_BUTTONS.map(({ label: buttonLabel, icon: ButtonIcon, snippet }) => (
          <button
            key={buttonLabel}
            type="button"
            className="markdown-editor-btn"
            onClick={() => {
              insert(() => snippet);
            }}
          >
            <ButtonIcon size={16} aria-hidden />
            {buttonLabel}
          </button>
        ))}
        <button
          type="button"
          className="markdown-editor-btn"
          onClick={() => {
            insert(linkSnippet);
          }}
        >
          <LinkSimpleIcon size={16} aria-hidden />
          Link
        </button>
        <button
          type="button"
          className="markdown-editor-btn"
          disabled={!canUpload}
          onClick={() => {
            fileInputRef.current?.click();
          }}
        >
          <ImageIcon size={16} aria-hidden />
          Image
        </button>
        <button
          type="button"
          className="markdown-editor-btn markdown-editor-view-btn"
          onClick={() => {
            setView(view === "write" ? "preview" : "write");
          }}
        >
          {view === "write" ? "Preview" : "Write"}
        </button>
      </div>
      <input
        ref={fileInputRef}
        type="file"
        accept="image/*"
        className="sr-only"
        aria-label="Image file"
        tabIndex={-1}
        onChange={(event) => {
          const file = event.target.files?.[0];
          if (file) void uploadImage(file);
          event.target.value = "";
        }}
      />
      <div className="markdown-editor-panes">
        <textarea
          ref={textareaRef}
          id={inputId}
          className="markdown-editor-input form-input"
          maxLength={maxLength}
          value={value}
          onChange={(event) => {
            onChange(event.target.value);
          }}
        />
        <div className="markdown-editor-preview">
          {value.trim() === "" ? (
            <p className="admin-empty">The preview appears here.</p>
          ) : (
            <Markdown content={previewContent} images={images} cards />
          )}
        </div>
      </div>
    </div>
  );
}
