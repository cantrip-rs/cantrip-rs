use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Dauthi Warlord's power is equal to the number of creatures on the battlefield with shadow" (CR 604.3, layer 7a): a
/// characteristic-defining ability counting every controller's creatures with shadow, as the earlier layers made them, the
/// Warlord itself among them because it has shadow.
fn power_is_creatures_with_shadow_on_the_battlefield(q: &dyn LayerQuery, _source: ObjectId, chars: &mut Chars) {
    let n = q
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| {
            let c = q.chars(id);
            c.is(CardType::Creature) && c.keywords.has(Keyword::Shadow)
        })
        .count() as i32;
    chars.power = Some(n);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_is_creatures_with_shadow_on_the_battlefield,
        "Dauthi Warlord's power is equal to the number of creatures on the battlefield with shadow.",
    )
    .lost_pt(0, 1)],
    ..oracle::DAUTHI_WARLORD
};
