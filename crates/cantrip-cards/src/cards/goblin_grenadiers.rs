use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

static SACRIFICE: Question = Question::new(
    "SacrificeGrenadiers", "sacrifice this creature?",
    "If you do, destroy the chosen creature and land", "Sacrifice", "Don't sacrifice",
);

/// "You may sacrifice it. If you do, destroy target creature and target land." (CR 608.2c-d, 701.21a, 701.8a): the sacrifice is made as
/// the ability resolves, not as a cost, and both targets, read before it, are destroyed at once. A target that has become illegal is
/// left alone while the other is destroyed (CR 608.2b).
fn sacrifice_and_destroy_creature_and_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let victims = targets::legal_objects(g, item);
    if g.can_sacrifice(item.controller, item.object)
        && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&SACRIFICE))?
        && !g.sacrifice(item.controller, &[item.object]).is_empty()
    {
        g.destroy_all(&victims);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
            sacrifice_and_destroy_creature_and_land,
            "Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do, destroy target creature and target land.",
        )
        .targets(&[targets::CREATURE, targets::LAND]),
    ],
    ..oracle::GOBLIN_GRENADIERS
};
