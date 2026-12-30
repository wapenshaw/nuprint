// What search engines read about NuPrint and its demo video (schema.org).
import { notes, version } from "../lib/release";

export const app = {
  "@context": "https://schema.org",
  "@type": "SoftwareApplication",
  name: "NuPrint",
  description: "Free thermal printer app for Windows, macOS and Linux. Prints notes, pictures and PDF pages from a computer to a pocket Bluetooth thermal printer.",
  url: "https://nuprint.app/",
  image: "https://nuprint.app/og.png",
  screenshot: "https://nuprint.app/images/app-text.png",
  applicationCategory: "UtilitiesApplication",
  operatingSystem: "Windows 10, Windows 11, macOS 14, Linux",
  softwareVersion: version,
  downloadUrl: notes,
  license: "https://github.com/wapenshaw/nuprint/blob/master/LICENSE",
  isAccessibleForFree: true,
  offers: {
    "@type": "Offer",
    price: "0",
    priceCurrency: "USD",
  },
  featureList: ["Print notes with headings", "Print pictures", "Print PDF pages", "Exact preview of the printed dots", "No phone app, pairing or printer driver", "Step-by-step printer setup", "Command search with Ctrl+K", "Paper use statistics"],
  softwareHelp: "https://nuprint.app/guide",
  author: {
    "@type": "Person",
    name: "Siddharth Abbineni",
    url: "https://www.siddharthabbineni.in",
  },
  sameAs: ["https://github.com/wapenshaw/nuprint", "https://apps.microsoft.com/detail/9NW47STT70BG"],
};

export const video = {
  "@context": "https://schema.org",
  "@type": "VideoObject",
  name: "NuPrint: a free thermal printer app for Windows, Mac and Linux",
  description: "Write a note, check the exact-size preview and press Print: NuPrint printing to a pocket Bluetooth thermal printer from a computer, with no phone app.",
  thumbnailUrl: "https://nuprint.app/demo-poster.jpg",
  uploadDate: "2026-11-15",
  duration: "PT30S",
  contentUrl: "https://youtu.be/3epwBCVY-1Y",
  embedUrl: "https://www.youtube.com/embed/3epwBCVY-1Y",
};
