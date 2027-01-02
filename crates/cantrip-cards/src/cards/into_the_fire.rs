use cantrip_api::*;
use cantrip_mechanics::effects::bottom_any_number_then_draw_that_many_plus_one;
use cantrip_oracle as oracle;

/// "Into the Fire deals 2 damage to each creature, planeswalker, and battle." (CR 120.3): one damage event for every permanent
/// that is any of the three as the spell resolves, each once, whoever controls or protects it.
fn two_to_each_creature_planeswalker_and_battle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) || chars.is(CardType::Planeswalker) || chars.is(CardType::Battle)
        })
        .map(|id| (item.object, Target::Object(id), 2))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

static MODES: ModalDef = modes(&[
    mode(two_to_each_creature_planeswalker_and_battle, "Into the Fire deals 2 damage to each creature, planeswalker, and battle."),
    mode(
        bottom_any_number_then_draw_that_many_plus_one,
        "Put any number of cards from your hand on the bottom of your library, then draw that many cards plus one.",
    ),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODES),..oracle::INTO_THE_FIRE };
