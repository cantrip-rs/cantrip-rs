use cantrip_api::*;
use cantrip_mechanics::{choose_color, effects, regenerate, triggers};
use cantrip_oracle as oracle;

/// "{G}: This creature becomes the color of your choice until end of turn." (CR 105.3, 611.2a): the colour is chosen as the ability
/// resolves, and replaces the colours it has until the end of the turn.
fn become_a_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = choose_color(g, item.controller, item.object)?;
    instruction(g, |g| {
        g.add_effect(item.object, item.object, EffectKind::SetColors(ColorSet::of(color)), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_a_creature),
            effects::plus_one_counter_on_this,
            "Whenever this creature deals damage to a creature, put a +1/+1 counter on this creature.",
        ),
        ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature."),
        ability(cost("{G}"), become_a_color, "{G}: This creature becomes the color of your choice until end of turn."),
    ],
    ..oracle::SPIRITMONGER
};
