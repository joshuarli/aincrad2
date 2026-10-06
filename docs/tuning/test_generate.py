import copy
import json
import pathlib
import tempfile
import unittest
import generate


def catalogue():
    reader = {'path': 'crates/sim/src/life/home.rs', 'line': 3, 'function': 'decide', 'owner': 'TuningDef', 'field': 'foo', 'expression': 'content.tuning.foo', 'evidence': 'typed-chain'}
    number = {'selector': 'tuning.foo.arg[0]', 'value': 10, 'category': 'tuning', 'authored_path': 'rules/world/tuning.kdl', 'authored_line': 2, 'compiled': [{'pointer': '/tuning/foo', 'owner': 'TuningDef', 'field': 'foo'}], 'readers': [reader], 'mapping': {'status': 'mapped'}, 'variants': [{'value': 9, 'outcome': {'status': 'valid', 'overlay': '/tmp/frozen/overlays/0001.kdl'}}, {'value': 11, 'outcome': {'status': 'invalid', 'reason': '/tmp/frozen/world/rules/world/tuning.kdl:2: outside range'}}]}
    other = copy.deepcopy(number)
    other['selector'] = 'tuning.bar.arg[0]'
    return {'numbers': [number, other], 'scope': 'fixture', 'source_fingerprint': 'baseline', 'provenance': {'baseline_fingerprint_verified': 'baseline'}}


class GeneratedInventory(unittest.TestCase):
    def test_every_number_and_reader_survives_without_transient_paths(self):
        raw = catalogue()
        with tempfile.TemporaryDirectory() as directory:
            result = generate.build(raw, [], pathlib.Path(directory))
            self.assertEqual([number['selector'] for number in result['numbers']], ['tuning.foo.arg[0]', 'tuning.bar.arg[0]'])
            self.assertEqual(len(result['read_sites']), 1)
            self.assertTrue(all(number['effects']['status'] == 'unmeasured' for number in result['numbers']))
            self.assertNotIn('/tmp/', json.dumps(result))
            self.assertIn('life/home.rs', json.dumps(result))
            self.assertEqual(result['numbers'][0]['variants'][1]['outcome']['reason'], 'content/rules/world/tuning.kdl:2: outside range')
            self.assertEqual(len((pathlib.Path(directory) / 'catalogue.tsv').read_text().splitlines()), 3)
        self.assertIn('overlay', raw['numbers'][0]['variants'][0]['outcome'])

    def test_measured_zero_and_unmeasured_remain_distinct(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            experiment = {'format': 1, 'command': 'sweep', 'baseline_fingerprint': 'baseline', 'parameter': 'tuning.foo.arg[0]', 'trials': [{'name': 'point-0000', 'value': 9, 'status': 'measured', 'effects': [{'metric': 'funnel.boss2.formed_per_called_permille', 'difference': 0, 'interval': [0, 0], 'pairs': 3}]}]}
            path = root / 'experiment.json'
            path.write_text(json.dumps(experiment))
            result = generate.build(catalogue(), [path], root / 'tables')
            self.assertEqual(result['numbers'][0]['effects']['status'], 'measured')
            self.assertEqual(result['numbers'][0]['effects']['strongest_funnel_rates'][0]['difference'], 0)
            self.assertEqual(result['numbers'][1]['effects']['status'], 'unmeasured')
            experiment['baseline_fingerprint'] = 'different'
            path.write_text(json.dumps(experiment))
            with self.assertRaisesRegex(ValueError, 'baseline differs'):
                generate.build(catalogue(), [path], root / 'wrong')


if __name__ == '__main__':
    unittest.main()
