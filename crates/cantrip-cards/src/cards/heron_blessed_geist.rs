use cantrip_api::*;
use cantrip_mechanics::{tokens, you_control_an_enchantment};
use cantrip_oracle as oracle;

/// "Activate only if you control an enchantment": the activating player controls at least one enchantment permanent now
/// (CR 602.5b, 608.2c), read when the ability is activated.
fn you_control_an_enchantment_now(q: &dyn Query, asker: &Asker) -> bool {
    you_control_an_enchantment(q, asker.controller)
}

/// "{3}{W}, Exile this card from your graveyard: Create two 1/1 white Spirit creature tokens with flying. Activate only if you
/// control an enchantment and only as a sorcery." An activated ability that functions only in its owner's graveyard (CR
/// 113.6m); the exile is a cost (CR 602.2), sorcery speed (CR 602.5d).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{W}").and(EXILE_THIS),
        tokens::create_white_flying_spirits::<2>,
        "{3}{W}, Exile this card from your graveyard: Create two 1/1 white Spirit creature tokens with flying. Activate only if you control an enchantment and only as a sorcery.",
    )
    .from(ZoneKind::Graveyard)
    .sorcery_speed()
    .condition(you_control_an_enchantment_now)],
    ..oracle::HERON_BLESSED_GEIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
