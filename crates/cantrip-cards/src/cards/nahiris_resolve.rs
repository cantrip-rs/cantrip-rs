use cantrip_api::*;
use cantrip_mechanics::{choose, delayed, select, statics, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, exile any number of nontoken artifacts and/or creatures you control. Return those cards to
/// the battlefield under their owner's control at the beginning of your next upkeep." (CR 513.1, 400.7, 603.7c, 101.4): chosen as
/// the ability resolves, exiled together; the delayed ability returns the cards still in exile.
fn exile_any_number(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let able: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            !g.obj(id).token && (chars.is(CardType::Artifact) || chars.is(CardType::Creature))
        })
        .collect();
    let rule = select::cards(select::ANY_NUMBER).called("nontoken artifact or creature");
    let chosen = choose::select(g, item.controller, item.object, Purpose::Exile, able, rule)?;
    let exiled = g.exile_all(&chosen);
    g.end_sentence();
    delayed::at_your_next_upkeep_about(g, item, 0, &exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        exile_any_number,
        "At the beginning of your end step, exile any number of nontoken artifacts and/or creatures you control.",
    )],
    delayed: &[delayed_trigger(delayed::return_exiled_to_battlefield, "Return those cards to the battlefield under their owner's control at the beginning of your next upkeep.")],
    statics: &[
        static_ability(Layer::Ability, statics::your_creatures, statics::have_haste, "Creatures you control get +1/+0 and have haste."),
        static_ability(Layer::PtModify, statics::your_creatures, statics::plus_pt::<1, 0>, "Creatures you control get +1/+0 and have haste.").continues(),
    ],
    ..oracle::NAHIRIS_RESOLVE
};
