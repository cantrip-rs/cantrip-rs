use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "{R}, {T}: Destroy target artifact. That artifact deals damage equal to its mana value to this creature." (CR 608.2h): the
/// mana value is read from the artifact as it last was, before it is destroyed. Nothing happens when the target is gone (CR 608.2b).
fn destroy_it_and_it_damages_me(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    let mana_value = g.mana_value(artifact);
    destroy_target(g, item, 0);
    g.end_sentence();
    g.damage(artifact, Target::Object(item.object), mana_value);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}").and(TAP), destroy_it_and_it_damages_me, "{R}, {T}: Destroy target artifact. That artifact deals damage equal to its mana value to this creature.")
            .targets(&[targets::ARTIFACT]),
    ],
    ..oracle::GOBLIN_TINKERER
};
