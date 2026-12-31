use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Green cards": the color word read through this spell's words (CR 105.2, 612.2).
fn green_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Green))
}

/// "Allosaurus Rider's power and toughness are each equal to 1 plus the number of lands you control." (CR 604.3, 613.4a): a
/// characteristic-defining ability, so it applies in every zone, counting its controller's lands.
fn one_plus_lands_you_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let pt = 1 + lands::count_you_control(q, source, &|c| c.is(CardType::Land));
    chars.power = Some(pt);
    chars.toughness = Some(pt);
}

pub static CARD: CardDef = CardDef {
    // "You may exile two green cards from your hand rather than pay this spell's mana cost" (CR 118.9).
    ways: &[way(exile_from_hand(2, green_card), ZoneKind::Hand, "Exile two green cards from your hand")],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        one_plus_lands_you_control,
        "Allosaurus Rider's power and toughness are each equal to 1 plus the number of lands you control.",
    )
    .lost_pt(1, 1)],
    ..oracle::ALLOSAURUS_RIDER
};
