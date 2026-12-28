use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "{5}, Exile this card from your graveyard: Create a tapped 3/2 red and white Spirit creature token." An activated ability
/// that works only from its owner's graveyard (CR 113.6m) and at instant speed, so no `sorcery_speed`. The token enters tapped
/// (CR 110.5b, 111.1); exiling the card is a cost (CR 602.2), so it stays in exile even if the ability is countered.
fn tapped_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::SPIRIT_3_2_RED_WHITE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}").and(EXILE_THIS),
        tapped_spirit,
        "{5}, Exile this card from your graveyard: Create a tapped 3/2 red and white Spirit creature token.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::ILLUSTRIOUS_HISTORIAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_3_2_RED_WHITE];
