use cantrip_api::*;
use cantrip_mechanics::replacements::{exile_instead_apply, opponents_creature_would_die};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target player's graveyard. Draw a card." (CR 701.13, 121.1); the draw happens whether or not the graveyard is exiled.
fn exile_graveyard_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_first_target_players_graveyard(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(ReplacementKind::ZoneChange, opponents_creature_would_die, exile_instead_apply,
        "If a creature an opponent controls would die, exile it instead.")],
    abilities: &[ability(cost("{2}").and(TAP).and(SACRIFICE_THIS), exile_graveyard_and_draw,
        "{2}, {T}, Sacrifice Stone of Erech: Exile target player's graveyard. Draw a card.")
        .targets(&[targets::PLAYER])],
    ..oracle::STONE_OF_ERECH
};
