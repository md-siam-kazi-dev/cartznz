"use client";

import { EditorContent, useEditor, useEditorState } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";
import Link from "@tiptap/extension-link";
import Image from "@tiptap/extension-image";
import Placeholder from "@tiptap/extension-placeholder";
import { Table } from "@tiptap/extension-table";
import TableCell from "@tiptap/extension-table-cell";
import TableHeader from "@tiptap/extension-table-header";
import TableRow from "@tiptap/extension-table-row";
import Youtube from "@tiptap/extension-youtube";
import { toast } from "sonner";

import { Button, buttonVariants } from "@/components/ui/button";
import { uploadProductImageAction } from "@/actions/catalog";
import { cn } from "@/lib/utils";

/**
 * TipTap rich text editor for blog articles. Emits HTML on every
 * change; the backend stores it and the public article page
 * renders it through the allowlist sanitizer (which keeps these
 * exact constructs: headings, lists, quotes, links, images with
 * alt, code blocks, tables, and YouTube embeds).
 */
export function RichTextEditor({
  value,
  onChange,
}: {
  value: string;
  onChange: (html: string) => void;
}) {
  const editor = useEditor({
    immediatelyRender: false,
    extensions: [
      StarterKit.configure({ link: false }),
      Link.configure({ openOnClick: false, autolink: true }),
      Image.configure({ inline: false }),
      Table.configure({ resizable: false }),
      TableRow,
      TableCell,
      TableHeader,
      Youtube.configure({ nocookie: true, width: 640, height: 360 }),
      Placeholder.configure({ placeholder: "Write the article…" }),
    ],
    content: value,
    onUpdate: ({ editor: current }) => onChange(current.getHTML()),
    editorProps: {
      attributes: {
        class:
          "min-h-72 px-4 py-3 text-sm leading-7 outline-none [&_h2]:mb-2 [&_h2]:mt-6 [&_h2]:text-2xl [&_h2]:font-bold [&_h3]:mb-2 [&_h3]:mt-5 [&_h3]:text-xl [&_h3]:font-semibold [&_img]:my-3 [&_img]:max-w-full [&_img]:rounded-lg [&_ol]:list-decimal [&_ol]:pl-6 [&_p]:my-2 [&_pre]:overflow-x-auto [&_pre]:rounded-lg [&_pre]:bg-muted [&_pre]:p-3 [&_table]:w-full [&_table]:border-collapse [&_td]:border [&_td]:border-border [&_td]:p-2 [&_th]:border [&_th]:border-border [&_th]:p-2 [&_ul]:list-disc [&_ul]:pl-6 [&_iframe]:my-3 [&_iframe]:aspect-video [&_iframe]:w-full [&_blockquote]:border-l-4 [&_blockquote]:border-border [&_blockquote]:pl-4 [&_blockquote]:italic",
      },
    },
  });

  const state = useEditorState({
    editor,
    selector: ({ editor: current }) => ({
      bold: current?.isActive("bold") ?? false,
      italic: current?.isActive("italic") ?? false,
      h2: current?.isActive("heading", { level: 2 }) ?? false,
      h3: current?.isActive("heading", { level: 3 }) ?? false,
      bullet: current?.isActive("bulletList") ?? false,
      ordered: current?.isActive("orderedList") ?? false,
      quote: current?.isActive("blockquote") ?? false,
      code: current?.isActive("codeBlock") ?? false,
      link: current?.isActive("link") ?? false,
    }),
  });

  if (!editor) return null;

  const toolButton = (
    label: string,
    active: boolean,
    action: () => void,
    title?: string,
  ) => (
    <Button
      type="button"
      size="sm"
      variant={active ? "default" : "ghost"}
      className="h-8 px-2 text-xs"
      onClick={action}
      title={title ?? label}
    >
      {label}
    </Button>
  );

  function addLink() {
    const previous = editor?.getAttributes("link").href as string | undefined;
    const url = window.prompt("Link URL", previous ?? "https://");
    if (url === null) return;
    if (!editor) return;
    if (url.trim() === "") {
      editor.chain().focus().extendMarkRange("link").unsetLink().run();
    } else {
      editor.chain().focus().extendMarkRange("link").setLink({ href: url.trim() }).run();
    }
  }

  function addImageByUrl() {
    const url = window.prompt("Image URL");
    if (!url?.trim()) return;
    const alt = window.prompt("Alt text (describes the image for SEO and screen readers)") ?? "";
    editor?.chain().focus().setImage({ src: url.trim(), alt }).run();
  }

  async function uploadImage(file: File) {
    const dataUrl = await new Promise<string>((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => resolve(reader.result as string);
      reader.onerror = () => reject(new Error("read failed"));
      reader.readAsDataURL(file);
    }).catch(() => null);
    if (!dataUrl) {
      toast.error("Could not read that file.");
      return;
    }
    const result = await uploadProductImageAction({
      filename: file.name,
      data_base64: dataUrl,
    });
    if (!result.ok) {
      toast.error(result.error.message);
      return;
    }
    const alt = window.prompt("Alt text (describes the image for SEO and screen readers)") ?? "";
    editor?.chain().focus().setImage({ src: result.data.url, alt }).run();
  }

  function addYoutube() {
    const url = window.prompt("YouTube video URL");
    if (!url?.trim()) return;
    editor?.chain().focus().setYoutubeVideo({ src: url.trim() }).run();
  }

  return (
    <div className="overflow-hidden rounded-md border border-input bg-background">
      <div className="flex flex-wrap items-center gap-0.5 border-b border-border bg-muted/40 p-1.5">
        {toolButton("B", state?.bold ?? false, () =>
          editor.chain().focus().toggleBold().run(),
        )}
        {toolButton("I", state?.italic ?? false, () =>
          editor.chain().focus().toggleItalic().run(),
        )}
        {toolButton("H2", state?.h2 ?? false, () =>
          editor.chain().focus().toggleHeading({ level: 2 }).run(),
        )}
        {toolButton("H3", state?.h3 ?? false, () =>
          editor.chain().focus().toggleHeading({ level: 3 }).run(),
        )}
        {toolButton("• List", state?.bullet ?? false, () =>
          editor.chain().focus().toggleBulletList().run(),
        )}
        {toolButton("1. List", state?.ordered ?? false, () =>
          editor.chain().focus().toggleOrderedList().run(),
        )}
        {toolButton("Quote", state?.quote ?? false, () =>
          editor.chain().focus().toggleBlockquote().run(),
        )}
        {toolButton("Code", state?.code ?? false, () =>
          editor.chain().focus().toggleCodeBlock().run(),
        )}
        {toolButton("Link", state?.link ?? false, addLink)}
        {toolButton("Image URL", false, addImageByUrl)}
        <label
          htmlFor="rte-image-upload"
          className={cn(
            buttonVariants({ variant: "ghost", size: "sm" }),
            "h-8 cursor-pointer px-2 text-xs",
          )}
        >
          Upload image
        </label>
        {toolButton("YouTube", false, addYoutube)}
        {toolButton("Table", false, () =>
          editor
            .chain()
            .focus()
            .insertTable({ rows: 3, cols: 3, withHeaderRow: true })
            .run(),
        )}
        {toolButton("—", false, () =>
          editor.chain().focus().setHorizontalRule().run(),
          "Horizontal separator",
        )}
        {toolButton("Undo", false, () => editor.chain().focus().undo().run())}
        {toolButton("Redo", false, () => editor.chain().focus().redo().run())}
      </div>
      <EditorContent editor={editor} />
      <input
        id="rte-image-upload"
        type="file"
        accept="image/jpeg,image/png,image/gif,image/webp"
        className="hidden"
        onChange={(event) => {
          const file = event.target.files?.[0];
          event.target.value = "";
          if (file) void uploadImage(file);
        }}
      />
    </div>
  );
}
