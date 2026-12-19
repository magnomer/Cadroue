using System.Globalization;

namespace Cadroue.Deportment.Kiln;

internal static class QKilnGuide
{
    internal static string QKilnNoticeRead(string lKilnRate, bool lKilnPicture, Func<string, string> lKilnWord)
    {
        if (string.IsNullOrWhiteSpace(lKilnRate)) { return string.Empty; }
        (_, string lKilnOption, string lKilnRange) = QKilnRateRead(lKilnRate, lKilnPicture);
        if (lKilnOption.Length == 0) { return string.Empty; }
        string lKilnKey = lKilnPicture ? "Encoder.Video.FFmpegOption" : "Encoder.Audio.FFmpegOption";
        return lKilnRange.Length > 0
            ? string.Format(CultureInfo.CurrentCulture, lKilnWord(lKilnKey + "Range"), lKilnOption, lKilnRange)
            : string.Format(CultureInfo.CurrentCulture, lKilnWord(lKilnKey), lKilnOption);
    }

    internal static string QKilnRateResolve(string lKilnRate, bool lKilnPicture, Func<string, string> lKilnWord)
    {
        (string lKilnLabel, _, _) = QKilnRateRead(lKilnRate, lKilnPicture);
        return lKilnLabel.Length > 0 ? lKilnLabel : lKilnWord("Terms.Quality");
    }

    private static (string Label, string Option, string Range) QKilnRateRead(string lKilnRate, bool lKilnPicture)
    {
        string lKilnLabel = lKilnRate.Trim().ToUpperInvariant();
        if (lKilnPicture)
        {
            if (lKilnLabel.Contains("CRF", StringComparison.Ordinal)
                || lKilnLabel.Contains("CONSTANT QUALITY (CQ)", StringComparison.Ordinal)
                || lKilnLabel.Contains("CONSTRAINED QUALITY", StringComparison.Ordinal))
                return ("CRF", "-crf", "0-51, lower is better");
            if (lKilnLabel.Contains("ICQ", StringComparison.Ordinal))
                return ("Global quality", "-global_quality", "1-51, lower is better");
            if (lKilnLabel.Contains("QVBR", StringComparison.Ordinal))
                return ("QVBR quality level", "-qvbr_quality_level", "0-51, lower is better");
            if (lKilnLabel.Contains("CQ", StringComparison.Ordinal)
                && !lKilnLabel.Contains("CQP", StringComparison.Ordinal))
                return ("CQ", "-cq", "0-51, lower is better");
            if (lKilnLabel.Contains("QP", StringComparison.Ordinal)
                || lKilnLabel.Contains("QUANTIZER", StringComparison.Ordinal))
                return ("QP", "-qp", "0-51, lower is better");
            if (lKilnLabel.Contains("BITRATE", StringComparison.Ordinal)
                || lKilnLabel.Contains("CBR", StringComparison.Ordinal)
                || lKilnLabel.Contains("VBR", StringComparison.Ordinal)
                || lKilnLabel.Contains("ABR", StringComparison.Ordinal))
                return ("Target bitrate", "-b:v", string.Empty);
            return (string.Empty, string.Empty, string.Empty);
        }

        if (lKilnLabel.Contains("BITRATE", StringComparison.Ordinal)
            || lKilnLabel.Contains("CBR", StringComparison.Ordinal)
            || lKilnLabel.Contains("ABR", StringComparison.Ordinal))
            return ("Target bitrate", "-b:a", string.Empty);
        if (lKilnLabel.Contains("VBR", StringComparison.Ordinal)
            || lKilnLabel.Contains("QUALITY", StringComparison.Ordinal))
            return ("VBR quality", "-q:a", string.Empty);
        if (lKilnLabel == "Q")
            return (string.Empty, "-q:a", string.Empty);
        return (string.Empty, string.Empty, string.Empty);
    }

    internal static string QKilnSpeedResolve(string lKilnEncoder) =>
        QKilnCoderRead(lKilnEncoder) switch
        {
            "libaom-av1" => "Speed (cpu-used)",
            "librav1e" => "Speed",
            "h264_amf" or "hevc_amf" or "av1_amf" => "Quality preset",
            _ => "Speed preset",
        };

    internal static string QKilnCoderRead(string lKilnEncoder)
    {
        int lKilnIndex = lKilnEncoder.LastIndexOf(" / ", StringComparison.Ordinal);
        return (lKilnIndex >= 0 ? lKilnEncoder.Substring(lKilnIndex + 3) : lKilnEncoder).Trim().ToLowerInvariant();
    }

    internal static string QKilnHintRead(string lKilnEncoder, bool lKilnPicture)
    {
        string lKilnToken = QKilnCoderRead(lKilnEncoder);
        if (lKilnPicture)
        {
            return lKilnToken switch
            {
                "libx264" => "libx264 CRF default is 23. " +
                    "Lossless uses -crf 0 (x264) or -x265-params lossless=1 (x265).",
                "libx265" => "libx265 CRF default is 28. " +
                    "Lossless uses -crf 0 (x264) or -x265-params lossless=1 (x265).",
                "libaom-av1" => "libaom has no -preset: speed is -cpu-used 0-8. " +
                    "Constant quality sets -b:v 0; constrained quality caps the CRF target at 4M.",
                "libsvtav1" => "SVT-AV1 preset is numeric 0-13, " +
                    "where 0 is slowest and 13 fastest - not an x264 word.",
                "librav1e" => "rav1e quantizer runs 0-255, not 0-51 or 0-63. " +
                    "There is no CRF and no preset.",
                "h264_nvenc" or "hevc_nvenc" or "av1_nvenc" =>
                    "NVENC -cq 0 means automatic. Legacy presets " +
                    "(slow/medium/fast/hp/hq/ll/llhq/llhp/lossless) still parse " +
                    "but are deprecated in favour of p1-p7.",
                "h264_qsv" or "hevc_qsv" or "av1_qsv" =>
                    "QSV has no -rc option: the mode follows from which of " +
                    "-b:v, -global_quality and -look_ahead is set. " +
                    "Preset numbering is inverted (veryslow=1, veryfast=7).",
                "h264_amf" or "hevc_amf" =>
                    "AMF uses -qp_i/-qp_p/-qp_b rather than a single quantizer. " +
                    "There is no -preset in the x264 sense.",
                "av1_amf" => "AV1 AMF differs from H.264/HEVC AMF: " +
                    "quantizer range is 0-255, there is no -qp_b, and -quality adds high_quality.",
                _ => string.Empty,
            };
        }

        return lKilnToken switch
        {
            "aac" => "Native AAC. -q:a VBR is experimental and its bitrate varies; " +
                "a target bitrate is the reliable control.",
            "libfdk_aac" => "Fraunhofer FDK AAC. " +
                "Requires a special (often non-free) FFmpeg build; HE/HEv2 suit low bitrates.",
            "aac_mf" => "Media Foundation AAC (Windows system encoder).",
            "libmp3lame" => "LAME MP3. VBR quality runs 0-9 where 0 is best (about V0); " +
                "ABR and CBR use a target bitrate.",
            "libopus" or "opus" => "Opus. -vbr picks VBR, constrained VBR or CBR; " +
                "complexity 0-10 trades speed for quality; the bitrate is a target.",
            "libvorbis" => "Vorbis quality -q:a runs -1 to 10 where higher is better; " +
                "5 is a common transparent setting.",
            "flac" => "FLAC is lossless; the compression level 0-12 trades encode time " +
                "for file size, not quality.",
            "alac" => "Apple Lossless. Bit depth follows the source sample format.",
            "ac3" or "ac3_fixed" or "ac3_mf" =>
                "AC-3 (Dolby Digital) is CBR; valid bitrates and channel counts are codec-constrained.",
            "eac3" => "E-AC-3 (Dolby Digital Plus). " +
                "Valid bitrates and channel counts are codec-constrained.",
            _ => string.Empty,
        };
    }

    internal static (bool Visible, string Caption) QKilnAudioResolve(string lKilnEncoder) =>
        QKilnCoderRead(lKilnEncoder) switch
        {
            "libopus" or "opus" => (true, "Complexity"),
            "flac" or "wavpack" => (true, "Compression level"),
            _ => (false, string.Empty),
        };

    internal static QKilnOption[] QKilnTuneBuild(string lKilnEncoder) =>
        QKilnCoderRead(lKilnEncoder) switch
        {
            "libx264" or "libx265" =>
            [
                new("none", "None"),
                new("film", "Film"),
                new("animation", "Animation"),
                new("grain", "Grain"),
                new("stillimage", "Still image"),
                new("fastdecode", "Fast decode"),
                new("zerolatency", "Zero latency"),
            ],
            "h264_nvenc" or "hevc_nvenc" or "av1_nvenc" =>
            [
                new("hq", "High quality"),
                new("uhq", "Ultra-high quality"),
                new("ll", "Low latency"),
                new("ull", "Ultra-low latency"),
                new("lossless", "Lossless"),
            ],
            "libaom-av1" =>
            [
                new("psnr", "PSNR"),
                new("ssim", "SSIM"),
            ],
            _ => [],
        };

    internal static string QKilnSourceRead(string lKilnValue, Func<string, string> lKilnWord) =>
        string.IsNullOrWhiteSpace(lKilnValue) ? lKilnWord("Encoder.Sample.Source") : lKilnValue;
}
