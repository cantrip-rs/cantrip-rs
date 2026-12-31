use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

fn non_brushwagg_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if !q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Brushwagg)))
}

/// "Until end of turn, target non-Brushwagg creature gets +1/+1 for each supertype, card type, and subtype it has." (CR 205,
/// 608.2h, 613.4c): counted once as it resolves, through the layers, every kind of subtype alike (a changeling has every creature
/// type, Brushwagg among them, so it is no legal target). Being a token is none of them.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let chars = g.chars(creature);
    let supertypes = [chars.supertypes.basic, chars.supertypes.legendary, chars.supertypes.snow, chars.supertypes.world];
    let n = supertypes.iter().filter(|&&has| has).count()
        + CardType::ALL.iter().filter(|&&kind| chars.is(kind)).count()
        + chars.subtypes.iter().count();
    g.add_effect(item.object, creature, EffectKind::Pump(n as i32, n as i32), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(non_brushwagg_creature)], effect), ..oracle::EMBIGGEN };
