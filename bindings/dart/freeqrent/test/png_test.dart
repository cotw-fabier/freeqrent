// PNG export (SPEC §2.1), built in here by this package's own user define.
import 'dart:io';
import 'dart:typed_data';

import 'package:freeqrent/freeqrent.dart';
import 'package:test/test.dart';

final font = File(
  '../../../crates/freeqrent-raster/tests/fonts/Inter-SemiBold.subset.ttf',
).readAsBytesSync();

const label =
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 90 30">'
    '<text x="2" y="22" font-size="20">Drill é</text></svg>';

/// Width and height from a PNG's header.
(int, int) size(Uint8List png) {
  expect(png.sublist(1, 4), 'PNG'.codeUnits);
  final data = ByteData.sublistView(png);
  return (data.getUint32(16), data.getUint32(20));
}

Matcher throwsCode(String code) =>
    throwsA(isA<FreeQrentException>().having((e) => e.code, 'code', code));

void main() {
  test('a code becomes a PNG of the width asked for', () {
    final svg = FreeQrent.render('https://example.com');
    expect(size(FreeQrent.svgToPng(svg, width: 300)), (300, 300));
  });

  test('text is drawn with the fonts supplied, and only those', () {
    final blank = FreeQrent.svgToPng(
      '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 90 30"/>',
      width: 90,
    );
    expect(FreeQrent.svgToPng(label, width: 90), blank);
    final drawn = FreeQrent.svgToPng(label, width: 90, fonts: [font]);
    expect(size(drawn), (90, 30));
    expect(drawn, isNot(blank));
    expect(FreeQrent.svgToPng(label, width: 90, fonts: [font, font]), drawn);
  });

  test('off the main isolate, many at once', () async {
    final want = FreeQrent.svgToPng(label, width: 90, fonts: [font]);
    final all = await Future.wait([
      for (var i = 0; i < 8; i++)
        FreeQrent.svgToPngAsync(label, width: 90, fonts: [font]),
    ]);
    expect(all, everyElement(want));
  });

  test('refusals carry their code', () {
    expect(
      () => FreeQrent.svgToPng('<svg', width: 9),
      throwsCode('invalid_svg'),
    );
    expect(() => FreeQrent.svgToPng('', width: 9), throwsCode('invalid_svg'));
    expect(
      () => FreeQrent.svgToPng(label, width: 1 << 30),
      throwsCode('raster_too_large'),
    );
    expect(
      () => FreeQrent.svgToPng(label, width: 9, fonts: [Uint8List(3)]),
      throwsCode('invalid_font'),
    );
    expect(
      () => FreeQrent.svgToPng(
        label.replaceFirst('<text', '<image href="/etc/hosts"/><text'),
        width: 9,
      ),
      throwsCode('external_image'),
    );
    expect(() => FreeQrent.svgToPng(label, width: 0), throwsRangeError);
  });
}
