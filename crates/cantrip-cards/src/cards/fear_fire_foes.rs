use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Damage can't be prevented this turn. Fear, Fire, Foes! deals X damage to target creature and 1 damage to each other creature
/// with the same controller." (CR 615.12, 120.3, 608.2): the damage is one event. With the target illegal the spell doesn't
/// resolve (CR 608.2b), so nothing happens.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    g.damage_cant_be_prevented();
    let controller = g.controller(target);
    let mut hits = vec![(item.object, Target::Object(target), item.x)];
    hits.extend(
        g.permanents_of(controller)
            .into_iter()
            .filter(|&other| other != target && g.chars(other).is(CardType::Creature))
            .map(|other| (item.object, Target::Object(other), 1)),
    );
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::FEAR_FIRE_FOES };
