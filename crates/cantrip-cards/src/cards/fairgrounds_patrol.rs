use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "{1}{W}, Exile this card from your graveyard: Create a 1/1 colorless Thopter artifact creature token with flying. Activate
/// only as a sorcery." An activated ability that functions only in its owner's graveyard (CR 113.6m); the exile is a cost
/// (CR 602.2), and sorcery speed (CR 602.5d).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(EXILE_THIS),
        tokens::create_a_thopter,
        "{1}{W}, Exile this card from your graveyard: Create a 1/1 colorless Thopter artifact creature token with flying. Activate only as a sorcery.",
    )
    .from(ZoneKind::Graveyard)
    .sorcery_speed()],
    ..oracle::FAIRGROUNDS_PATROL
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
