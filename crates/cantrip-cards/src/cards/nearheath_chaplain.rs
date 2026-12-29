use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "{2}{W}, Exile this card from your graveyard: Create two 1/1 white Spirit creature tokens with flying. Activate only as a
/// sorcery." An activated ability that functions only in its owner's graveyard (CR 113.6m); the exile is a cost (CR 602.2),
/// and sorcery speed (CR 602.5d).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{W}").and(EXILE_THIS),
        tokens::create_white_flying_spirits::<2>,
        "{2}{W}, Exile this card from your graveyard: Create two 1/1 white Spirit creature tokens with flying. Activate only as a sorcery.",
    )
    .from(ZoneKind::Graveyard)
    .sorcery_speed()],
    ..oracle::NEARHEATH_CHAPLAIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
