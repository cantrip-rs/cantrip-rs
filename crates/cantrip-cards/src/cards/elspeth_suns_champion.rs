use cantrip_api::*;
use cantrip_mechanics::{effects, statics, tokens};
use cantrip_oracle as oracle;

/// "+1: Create three 1/1 white Soldier creature tokens." Made together, as one event (CR 111.1, 701.7a).
fn make_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SOLDIER, 3)?;
    Ok(())
}

/// "\u{2212}3: Destroy all creatures with power 4 or greater." Each creature's power is read through the layers as the
/// ability resolves (CR 608.2h), whoever controls it, and they are destroyed at once (CR 701.8a); indestructible and
/// regeneration are the verb's.
fn destroy_big_creatures(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| g.chars(id).power.is_some_and(|p| p >= 4))
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

/// The emblem (CR 114.4): "Creatures you control get +2/+2 and have flying." Its controller is who got it.
pub static EMBLEM: CardDef = CardDef {
    name: "Elspeth, Sun's Champion emblem",
    has_cost: false,
    statics: &[
        static_ability(Layer::PtModify, statics::your_creatures, statics::plus_pt::<2, 2>, "Creatures you control get +2/+2"),
        static_ability(Layer::Ability, statics::your_creatures, statics::have_flying, "and have flying."),
    ],
    text: "Creatures you control get +2/+2 and have flying.",
    ..CardDef::BLANK
};

/// "\u{2212}7: You get an emblem with \"Creatures you control get +2/+2 and have flying.\""
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), make_soldiers, "+1: Create three 1/1 white Soldier creature tokens."),
        ability(loyalty(-3), destroy_big_creatures, "\u{2212}3: Destroy all creatures with power 4 or greater."),
        ability(loyalty(-7), emblem, "\u{2212}7: You get an emblem with \"Creatures you control get +2/+2 and have flying.\""),
    ],
    ..oracle::ELSPETH_SUNS_CHAMPION
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER, &EMBLEM];
