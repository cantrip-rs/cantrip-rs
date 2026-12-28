use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "Whenever Sonic the Hedgehog attacks, put a +1/+1 counter on each creature you control with flash or haste." (CR 603.2,
/// 122.1, 702.8, 702.10): the creatures are read when the ability resolves, not when it triggers, and a creature with flash or
/// haste is a creature that has the keyword (CR 702.8, 702.10). Sonic has haste itself, so it gets a counter too.
fn plus_one_counter_on_each_creature_you_control_with_flash_or_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && (g.chars(id).has(Keyword::Flash) || g.chars(id).has(Keyword::Haste)))
        .collect();
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, 1);
    Ok(())
}

/// "Whenever a creature you control with flash or haste is dealt damage" (CR 120.2, 603.2c, 702.8, 702.10): once for each such
/// creature dealt damage, however many sources dealt it at once (`when_dealt_damage`), and noncombat damage counts too.
fn to_a_creature_you_control_with_flash_or_haste(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    matches!(dealt.target, Target::Object(id) if q.controller(id) == me.controller
        && q.chars(id).is(CardType::Creature)
        && (q.chars(id).has(Keyword::Flash) || q.chars(id).has(Keyword::Haste)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS,
            plus_one_counter_on_each_creature_you_control_with_flash_or_haste,
            "Gotta Go Fast \u{2014} Whenever Sonic the Hedgehog attacks, put a +1/+1 counter on each creature you control with flash or haste.",
        ),
        triggered(
            when_dealt_damage(to_a_creature_you_control_with_flash_or_haste),
            tokens::create_a_tapped_treasure,
            "Whenever a creature you control with flash or haste is dealt damage, create a tapped Treasure token.",
        ),
    ],
    ..oracle::SONIC_THE_HEDGEHOG
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
