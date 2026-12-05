use cantrip_api::*;
use cantrip_mechanics::library::reveal_top_take_one_rest_to_graveyard;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// Reveal the top four cards of your library; you may put a permanent card from among them into your hand; put the rest
/// into your graveyard, together, in the order their owner arranges them (CR 404.3). With no permanent card among them there is nothing to decide.
/// Then create an Eldrazi Spawn.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    reveal_top_take_one_rest_to_graveyard(g, player, item.object, 4, cantrip_mechanics::targets::is_permanent_card)?;
    tokens::create(g, player, &tokens::ELDRAZI_SPAWN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::MALEVOLENT_RUMBLE };

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
