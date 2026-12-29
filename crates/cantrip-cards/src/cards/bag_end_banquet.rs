use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{lands, mana, tokens};
use cantrip_oracle as oracle;

/// "Create three Food tokens" (CR 111.1, 111.10b): made together, as one event.
fn three_foods(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::FOOD, 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this artifact enters, create three Food tokens." (CR 111.1, 701.7): the three are made together, as one event.
        triggered(
            THIS_ENTERS,
            three_foods,
            "When this artifact enters, create three Food tokens.",
        ),
        // "{T}: Add {C} for each Food you control" (CR 605.1a, 106.4): a mana ability that does not use the stack; the Foods are
        // counted as it resolves, tokens and cards alike, and an opponent's Foods do not count.
        mana_ability(
            TAP,
            add_by(mana::add_for_each_subtype_you_control::<{ Mana::C as u8 }, { lands::sub(Subtype::Food) }>),
            "{T}: Add {C} for each Food you control.",
        ),
    ],
    ..oracle::BAG_END_BANQUET
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
