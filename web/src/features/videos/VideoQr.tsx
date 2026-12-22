import { DownloadIcon } from "lucide-react";
import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { qrPng, qrSvg } from "@/lib/qr";
import { saveFile } from "@/lib/save-file";
import { Alert, AlertDescription } from "@/ui/alert";
import { Button } from "@/ui/button";
import { Card, CardTitle } from "@/ui/card";
import { ExternalLink } from "@/ui/external-link";
import { QrCode } from "@/ui/qr-code";
import { qrAddress } from "./qr-address";

/** The QR of a video's panel, to try and to print; or why there is none. */
export function VideoQr({ title, code }: { title: string; code: string | null }) {
  const { t } = useTranslation();
  const heading = useId();
  const [failed, setFailed] = useState(false);

  const png = async (address: string) => {
    setFailed(false);
    try {
      saveFile(await qrPng(address), `qr-${code}.png`);
    } catch {
      setFailed(true);
    }
  };

  return (
    <section aria-labelledby={heading}>
      <Card>
        <CardTitle id={heading}>{t("videos.qr.title")}</CardTitle>
        {code ? (
          <div className="flex flex-col items-center gap-4">
            <QrCode value={qrAddress(code)} label={t("videos.qr.image", { title })} />
            <p className="text-center text-sm">
              <ExternalLink href={qrAddress(code)}>{qrAddress(code)}</ExternalLink>
            </p>
            <p className="text-center text-sm text-text-muted">{t("videos.qr.help")}</p>
            <div className="flex flex-wrap justify-center gap-2">
              <Button
                variant="outline"
                onClick={() =>
                  saveFile(new Blob([qrSvg(qrAddress(code))], { type: "image/svg+xml" }), `qr-${code}.svg`)
                }
              >
                <DownloadIcon aria-hidden="true" />
                {t("videos.qr.svg")}
              </Button>
              <Button variant="outline" onClick={() => png(qrAddress(code))}>
                <DownloadIcon aria-hidden="true" />
                {t("videos.qr.png")}
              </Button>
            </div>
            {failed && (
              <Alert tone="danger">
                <AlertDescription>{t("videos.qr.pngFailed")}</AlertDescription>
              </Alert>
            )}
          </div>
        ) : (
          <p className="text-text-muted">{t("videos.qr.none")}</p>
        )}
      </Card>
    </section>
  );
}
