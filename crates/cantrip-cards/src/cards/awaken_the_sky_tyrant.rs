use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "When a source an opponent controls deals damage to you" (CR 120.3, 603.2): each source's damage event is its own trigger
/// (CR 603.2c), so two sources dealing damage at once trigger twice. Any damage counts, combat or not, if more than zero.
fn an_opponent_source_deals_damage_to_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { target: Target::Player(p), amount, controller, .. }
            if *amount > 0 && *p == me.controller && q.state().opponents(me.controller).any(|o| o == *controller) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Sacrifice this enchantment. If you do, create a 5/5 red Dragon creature token with flying" (CR 608.2c, 701.21a, 111.4):
/// nothing is created when the enchantment could not be sacrificed, as it has already left the battlefield (CR 400.7).
fn sacrifice_this_for_a_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.sacrifice(item.controller, &[item.object]).is_empty() {
        tokens::create(g, item.controller, &tokens::DRAGON_5_5, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, an_opponent_source_deals_damage_to_you),
        sacrifice_this_for_a_dragon,
        "When a source an opponent controls deals damage to you, sacrifice this enchantment. If you do, create a 5/5 red Dragon creature token with flying.",
    )],
    ..oracle::AWAKEN_THE_SKY_TYRANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAGON_5_5];
