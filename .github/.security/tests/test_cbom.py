"""Synthetic tests for CBOM comparison and PQC assessment (no network)."""
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import cbom_generate as generation
import cbom_generation_comparison as comparison
import pqc_readiness as readiness


def asset(name, ref, **algorithm):
    return {"type": "cryptographic-asset", "name": name, "bom-ref": ref,
            "cryptoProperties": {"assetType": "algorithm", "algorithmProperties": algorithm}}


def document(*assets):
    return {"bomFormat": "CycloneDX", "specVersion": "1.6", "components": list(assets)}


class CBOMTests(unittest.TestCase):
    def test_nested_and_duplicate_records(self):
        doc = document(asset("RSA-2048", "a"), {"type": "library", "components": [asset("RSA-2048", "b")]})
        rows = comparison.records(doc, "a.cdx")
        index, missing = comparison.index(rows, ["name"])
        self.assertEqual(len(index[("RSA-2048",)]), 2)
        self.assertEqual(missing, [])

    def test_missing_parameter_is_not_equal(self):
        rows = comparison.records(document(asset("RSA", "a")), "a.cdx")
        found, missing = comparison.index(rows, ["name", "parameter_set"])
        self.assertEqual(found, {})
        self.assertEqual(len(missing), 1)

    def test_provider_relationship_retained(self):
        doc = document(asset("RSA", "a"))
        doc["dependencies"] = [{"ref": "provider", "provides": ["a"]}]
        self.assertEqual(comparison.records(doc, "a.cdx")[0]["relationships"], doc["dependencies"])

    def test_algorithm_classification(self):
        rules = readiness.load_policy()["rule"]
        for name, expected in [("RSA-2048", "QUANTUM_VULNERABLE"), ("ML-KEM-768", "STANDARDIZED_PQC_FAMILY"), ("X25519MLKEM768", "HYBRID_REVIEW"), ("CRC32", "NOT_CRYPTOGRAPHIC"), ("SHA-1", "LEGACY_REVIEW"), ("unknown", "UNKNOWN"), ("AES-256-GCM", "PARAMETER_PURPOSE_REVIEW")]:
            with self.subTest(name=name):
                row = comparison.records(document(asset(name, "a")), "a.cdx")[0]
                found = readiness.assess(row, rules)
                self.assertEqual(found["status"], expected)
                self.assertEqual(found["usage"], "UNVERIFIED")

    def test_certificate_not_classified_as_algorithm(self):
        row = comparison.records(document({"type": "cryptographic-asset", "name": "RSA", "cryptoProperties": {"assetType": "certificate"}}), "a.cdx")[0]
        self.assertEqual(readiness.assess(row, readiness.load_policy()["rule"])["status"], "UNKNOWN")

    def test_policy_conflict(self):
        row = comparison.records(document(asset("RSA", "a")), "a.cdx")[0]
        rule = {"id": "test", "pattern": "RSA", "status": "TEST", "action": "review"}
        self.assertEqual(readiness.assess(row, [rule, {**rule, "id": "other"}])["status"], "POLICY_CONFLICT")

    def test_failed_and_empty_scans(self):
        with tempfile.TemporaryDirectory() as temp:
            out = Path(temp)
            items = []
            for name in ["empty.cdx", "failed.cdx", "missing.cdx", "skipped.cdx"]:
                items.append({"artifact": name, "version": "1.6", "applicable": name != "skipped.cdx", "generator_config": {"scope": "synthetic", "revision": "1.0.0"}})
            generation.write_json(out / "plan/plan.json", {"outputs": items})
            generation.write_json(out / "downloads.json", {"empty.cdx": True, "failed.cdx": True})
            target = out / "originals/empty.cdx/empty.cdx.json"
            generation.write_json(target, document())
            generation.write_json(target.parent / "status.json", {"status": "GENERATED", "sha256": generation.digest(target)})
            generation.write_json(out / "originals/failed.cdx/status.json", {"status": "FAILED"})
            rows = comparison.inspect(out)
            self.assertEqual([r["status"] for r in rows], ["GENERATED", "FAILED", "UNAVAILABLE", "NOT_APPLICABLE"])
            self.assertEqual(rows[0]["records"], [])
            self.assertIsNone(rows[1]["records"])
            comparison.report(out)
            readiness.report(out)
            data = json.loads((out / "assessment.json").read_text())
            self.assertEqual(data["conclusion"], "READINESS_NOT_ESTABLISHED")
            self.assertEqual(data["findings"], [])

    def test_two_inventory_overlap(self):
        a = comparison.records(document(asset("RSA", "a"), asset("RSA", "b")), "a.cdx")
        b = comparison.records(document(asset("RSA", "c"), asset("ML-KEM", "d")), "b.cdx")
        result = comparison.compare([{"artifact": "a.cdx", "records": a}, {"artifact": "b.cdx", "records": b}], [{"id": "name", "fields": ["name"]}])[0]
        self.assertEqual((result["shared"], result["only_a"], result["only_b"]), (1, 0, 1))
        self.assertEqual(len(next(g for g in result["groups"] if g["descriptor"] == ("RSA",))["a_records"]), 2)


if __name__ == "__main__":
    unittest.main()
