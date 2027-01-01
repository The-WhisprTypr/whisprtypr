import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger,
} from "@/components/ui/alert-dialog";
import type { ReactNode } from "react";

/** Ask before something that cannot be taken back. `children` is the button that asks. */
export function Confirm({ title, text, yes, onYes, children }: { title: string; text: string; yes: string; onYes: () => void; children: ReactNode }) {
  return (
    <AlertDialog>
      <AlertDialogTrigger asChild>{children}</AlertDialogTrigger>
      <AlertDialogContent className="max-w-[420px] rounded-xl">
        <AlertDialogHeader>
          <AlertDialogTitle className="text-[16px]">{title}</AlertDialogTitle>
          <AlertDialogDescription className="text-[14px] leading-5">{text}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel className="h-9 rounded-lg cursor-pointer">Cancel</AlertDialogCancel>
          <AlertDialogAction onClick={onYes} className="h-9 rounded-lg bg-destructive text-white hover:bg-destructive/90 cursor-pointer">{yes}</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
