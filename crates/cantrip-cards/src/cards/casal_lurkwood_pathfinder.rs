use cantrip_api::*;
use cantrip_mechanics::{effects, library, pump, select, trample_until_end_of_turn, triggers};
use cantrip_oracle as oracle;

/// "Search your library for a Forest card, put it onto the battlefield tapped, then shuffle." (CR 701.23, 205.3i): any card with the
/// land type Forest, basic or not; the search may find nothing (CR 701.23b).
fn search_for_a_forest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::FOREST_CARD, true)?;
    Ok(())
}

fn may_pay_to_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_to_transform(g, item, mana("{1}{G}"))
}

/// "Other legendary creatures you control get +2/+2 and gain trample until end of turn." (CR 611.2c, 613.6): those there as it
/// resolves, as one effect.
fn other_legendary_creatures_get_2_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature) && g.chars(id).supertypes.legendary)
        .collect();
    g.one_instruction(&mut |g| {
        for &creature in &others {
            trample_until_end_of_turn(g, item.object, creature);
            pump(g, item.object, creature, 2, 2);
        }
        Ok(())
    })
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_TRANSFORMS,
            other_legendary_creatures_get_2_and_trample,
            "When this creature transforms into Casal, Pathbreaker Owlbear, other legendary creatures you control get +2/+2 and gain trample until end of turn.",
        ),
        triggered(triggers::YOUR_UPKEEP, effects::transform_self, "At the beginning of your upkeep, transform Casal."),
    ],
    ..oracle::CASAL_PATHBREAKER_OWLBEAR
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            search_for_a_forest,
            "When Casal enters, search your library for a Forest card, put it onto the battlefield tapped, then shuffle.",
        ),
        triggered(triggers::THIS_ATTACKS, may_pay_to_transform, "Whenever Casal attacks, you may pay {1}{G}. If you do, transform her."),
    ],
    back: Some(&BACK),
    ..oracle::CASAL_LURKWOOD_PATHFINDER
};
