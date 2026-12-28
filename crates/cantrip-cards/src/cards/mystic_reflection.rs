use cantrip_api::*;
use cantrip_mechanics::{foretell, targets};
use cantrip_oracle as oracle;

/// "Choose target nonlegendary creature. The next time one or more creatures or planeswalkers enter this turn, they enter as copies of
/// the chosen creature." (CR 614.1c, 616.1c): whoever they enter under, the creature's copiable values read as they enter.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(original) = targets::object(g, item, 0) else { return Ok(()) };
    let kind = EffectKind::NextEnterAsCopies { card: g.card_id(&CARD), original };
    g.add_player_effect(item.controller, item.object, kind, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLEGENDARY_CREATURE], effect),
    foretell: Some(mana("{U}")),
    abilities: &[foretell::ABILITY],
    ..oracle::MYSTIC_REFLECTION
};
