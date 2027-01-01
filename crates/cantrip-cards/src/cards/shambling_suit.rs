use cantrip_api::*;
use cantrip_mechanics::lands::count_you_control;
use cantrip_oracle as oracle;

/// "Shambling Suit's power is equal to the number of artifacts and/or enchantments you control." (CR 604.3, 208.2a, layer 7a): a
/// characteristic-defining ability, so it works in every zone; a permanent that is both is counted once.
fn power_is_artifacts_and_enchantments(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.power = Some(count_you_control(q, source, &|c| c.is(CardType::Artifact) || c.is(CardType::Enchantment)));
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_is_artifacts_and_enchantments,
        "Shambling Suit's power is equal to the number of artifacts and/or enchantments you control.",
    )
    .lost_pt(0, 3)],
    ..oracle::SHAMBLING_SUIT
};
