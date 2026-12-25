use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets};
use cantrip_oracle as oracle;

/// "{2}{B}: Put a creature card exiled with Sisters of Stone Death onto the battlefield under your control." (CR 607.2a): the
/// creature cards linked to Sisters in exile; the one chosen enters under the ability's controller's control, untapped.
fn put_creature_exiled_with_sisters_onto_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled: Vec<ObjectId> = g.exiled_with(g.linked(item)).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let rule = select::creature_cards(select::exactly(1));
    let chosen = choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, exiled, rule)?;
    let Some(&card) = chosen.first() else { return Ok(()) };
    g.put_onto_battlefield(card, item.controller, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{G}"), effects::target_creature_blocks_this_creature_this_turn_if_able,
            "{G}: Target creature blocks Sisters of Stone Death this turn if able.")
            .targets(&[targets::CREATURE]),
        ability(cost("{B}{G}"), effects::exile_first_target_with_this,
            "{B}{G}: Exile target creature blocking or blocked by Sisters of Stone Death.")
            .targets(&[targets::CREATURE_BLOCKING_OR_BLOCKED_BY_SOURCE]),
        ability(cost("{2}{B}"), put_creature_exiled_with_sisters_onto_battlefield,
            "{2}{B}: Put a creature card exiled with Sisters of Stone Death onto the battlefield under your control."),
    ],
    ..oracle::SISTERS_OF_STONE_DEATH
};
