use cantrip_api::*;
use cantrip_mechanics::{attach, choose, targets};
use cantrip_oracle as oracle;

fn gains_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    attach::enchanted_creature_gains_until_end_of_turn(g, item, Keyword::Flying);
    Ok(())
}

fn gains_shroud(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    attach::enchanted_creature_gains_until_end_of_turn(g, item, Keyword::Shroud);
    Ok(())
}

/// "Enchanted creature gets +1/-1 or -1/+1 until end of turn": which is chosen as the ability resolves (CR 608.2d), and the
/// creature is the one the Aura is attached to then, or was as it left the battlefield (CR 608.2h). With the creature gone
/// there is nothing to choose about.
fn gets_one_or_the_other(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = g.obj(item.object).attached_to.filter(|&c| g.is_on_battlefield(c)) else { return Ok(()) };
    let aura = g.card_id(&CARD);
    let (power, toughness) = match choose::one_of(g, item.controller, item.object, vec![Label::Card(aura, 0), Label::Card(aura, 1)])? {
        0 => (1, -1),
        _ => (-1, 1),
    };
    cantrip_mechanics::pump(g, item.object, creature, power, toughness);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}"), attach::untap_enchanted, "{U}: Untap enchanted creature."),
        ability(cost("{U}"), gains_flying, "{U}: Enchanted creature gains flying until end of turn."),
        ability(cost("{U}"), gains_shroud, "{U}: Enchanted creature gains shroud until end of turn."),
        ability(cost("{1}"), gets_one_or_the_other, "{1}: Enchanted creature gets +1/-1 or -1/+1 until end of turn."),
    ],
    labels: &["+1/-1", "-1/+1"],
    enchant: Some(targets::CREATURE),
    ..oracle::PEMMINS_AURA
};
