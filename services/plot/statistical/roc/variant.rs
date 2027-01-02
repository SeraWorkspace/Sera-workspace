crate::plot_family! {
    pub enum RocVariant default Roc family "roc" {
        Roc             => "roc" | "basic" | "default" | "auc",
        PrecisionRecall => "precision_recall" | "pr" | "pr_curve" | "average_precision",
        Calibration     => "calibration" | "reliability" | "calibration_curve" | "brier",
        Threshold       => "threshold" | "thresholds" | "cutoff" | "f1",
        Gain            => "gain" | "cumulative_gain" | "gains" | "capture",
    }
}
