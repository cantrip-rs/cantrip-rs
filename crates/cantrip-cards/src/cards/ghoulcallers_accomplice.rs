use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "{3}{B}, Exile this card from your graveyard: Create a 2/2 black Zombie creature token. Activate only as a sorcery." An
/// activated ability that functions only in its owner's graveyard (CR 113.6m); exiling the card is a cost (CR 602.2), so the
/// card stays in exile even if the ability is countered (CR 701.6a). Sorcery speed (CR 602.5d).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{B}").and(EXILE_THIS),
        tokens::create_zombies::<1>,
        "{3}{B}, Exile this card from your graveyard: Create a 2/2 black Zombie creature token. Activate only as a sorcery.",
    )
    .from(ZoneKind::Graveyard)
    .sorcery_speed()],
    ..oracle::GHOULCALLERS_ACCOMPLICE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
