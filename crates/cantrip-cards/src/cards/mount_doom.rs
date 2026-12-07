use cantrip_api::*;
use cantrip_mechanics::{choose, effects, lands, select};
use cantrip_oracle as oracle;

/// "A legendary artifact" (CR 205.4a, 701.21a): a permanent with the artifact type and the legendary supertype, as the layers
/// give it now, other than the ability's source, which the cost sacrifices on its own ("Sacrifice Mount Doom and a legendary
/// artifact" names two permanents).
fn another_legendary_artifact(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && q.chars(id).is(CardType::Artifact) && q.chars(id).supertypes.legendary
}

/// "Choose up to two creatures, then destroy the rest." (CR 608.2c, 701.8a): the ability's controller chooses, from every
/// creature on the battlefield whoever controls it, none, one or two - none of them targets - and all the others are destroyed
/// together; regeneration and indestructible are the verb's business.
fn choose_up_to_two_creatures_then_destroy_the_rest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    let rule = select::Selection::of(select::up_to(2), &[select::CREATURE]).called("creature");
    let kept = choose::select(g, item.controller, item.object, Purpose::Keep, creatures.clone(), rule)?;
    let rest: Vec<ObjectId> = creatures.into_iter().filter(|id| !kept.contains(id)).collect();
    g.destroy_all(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        lands::pay_life_for_either(Color::Black, Color::Red, "{T}, Pay 1 life: Add {B} or {R}."),
        ability(
            cost("{1}{B}{R}").and(TAP),
            effects::damage_each_opponent_n::<1>,
            "{1}{B}{R}, {T}: Mount Doom deals 1 damage to each opponent.",
        ),
        ability(
            cost("{5}{B}{R}").and(TAP).and(SACRIFICE_THIS).and(sacrifice(1, another_legendary_artifact)),
            choose_up_to_two_creatures_then_destroy_the_rest,
            "{5}{B}{R}, {T}, Sacrifice Mount Doom and a legendary artifact: Choose up to two creatures, then destroy the rest. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::MOUNT_DOOM
};
