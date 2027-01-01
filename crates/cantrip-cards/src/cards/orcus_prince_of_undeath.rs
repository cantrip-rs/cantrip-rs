use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets, triggers};
use cantrip_oracle as oracle;

/// X as Orcus was cast (CR 107.3m), read as the permanent keeps it, or as it last did (CR 608.2h); 0 if it wasn't cast.
fn x_orcus_was_cast_with(q: &dyn Query, asker: &Asker) -> u32 {
    q.obj(asker.source).x
}

/// "Each other creature gets -X/-X until end of turn. You lose X life." (CR 611.2c, 119.3): the creatures as it resolves.
fn shrink_the_others(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).x;
    let orcus = item.object;
    effects::pump_creatures_other_than(g, orcus, &[orcus], -(x as i32), -(x as i32));
    g.end_sentence();
    g.lose_life(item.controller, x as i32);
    Ok(())
}

/// "Return up to X target creature cards with total mana value X or less from your graveyard to the battlefield. They gain
/// haste until end of turn." (CR 608.2b, 110.2a): the targets still legal enter together, then the ones that did gain haste.
fn return_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<(ObjectId, PlayerId)> = targets::legal_objects(g, item).into_iter().map(|c| (c, you)).collect();
    let entered = g.put_all_onto_battlefield(&cards)?;
    g.end_sentence();
    effects::each_gains_haste_until_end_of_turn(g, item, &entered);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(shrink_the_others, "Each other creature gets -X/-X until end of turn. You lose X life."),
    mode(return_with_haste, "Return up to X target creature cards with total mana value X or less from your graveyard to the battlefield. They gain haste until end of turn.")
        .targets(&[TargetSpec { min: 0, max: TargetSpec::COUNTED, ..targets::CREATURE_CARD_IN_YOUR_GRAVEYARD }
            .together(select::total_mana_value_at_most(TargetSpec::COUNTED))
            .labelled("Creature cards from your graveyard to return to the battlefield")]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODAL,
        "When Orcus enters, choose one \u{2014}\n\u{2022} Each other creature gets -X/-X until end of turn. You lose X life.\n\u{2022} Return up to X target creature cards with total mana value X or less from your graveyard to the battlefield. They gain haste until end of turn.",
    )
    .counted_by(x_orcus_was_cast_with)],
    ..oracle::ORCUS_PRINCE_OF_UNDEATH
};
