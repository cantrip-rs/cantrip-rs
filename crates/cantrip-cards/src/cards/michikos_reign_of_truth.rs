use cantrip_api::*;
use cantrip_mechanics::{exile_this_then_return_it_transformed, pump, statics, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+1 until end of turn for each artifact and/or enchantment you control" (CR 608.2h, 611.2a): counted once,
/// as the ability resolves, a permanent that is both counting once and the Saga itself counting while it is on the battlefield.
fn grow_for_each_artifact_and_or_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let counts = |c: &Chars| c.is(CardType::Artifact) || c.is(CardType::Enchantment);
    let n = g.permanents_of(item.controller).into_iter().filter(|&id| counts(&g.chars(id))).count() as i32;
    pump(g, item.object, creature, n, n);
    Ok(())
}

const TEXT: &str = "I, II \u{2014} Target creature gets +1/+1 until end of turn for each artifact and/or enchantment you control.";

pub static BACK: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        statics::plus_one_plus_one_per_artifact_and_or_enchantment_you_control,
        "This creature gets +1/+1 for each artifact and/or enchantment you control.",
    )],
    ..oracle::PORTRAIT_OF_MICHIKO
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, grow_for_each_artifact_and_or_enchantment, TEXT).targets(&[targets::CREATURE]),
        chapter(2, grow_for_each_artifact_and_or_enchantment, TEXT).targets(&[targets::CREATURE]),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    back: Some(&BACK),
    ..oracle::MICHIKOS_REIGN_OF_TRUTH
};
