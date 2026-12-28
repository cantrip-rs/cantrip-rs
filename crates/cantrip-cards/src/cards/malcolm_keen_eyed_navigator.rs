use cantrip_api::history::DamageDealt;
use cantrip_api::*;
use cantrip_mechanics::tokens::{self, TREASURE};
use cantrip_oracle as oracle;

/// "Pirates you control deal damage to your opponents" (CR 120.3, 109.2): damage, combat or not, from a permanent of `you` that was
/// a Pirate as it dealt it - a spell or a card in another zone is no "Pirate you control" - to another player and not to a
/// permanent. The word Pirate is read through Malcolm's text (CR 612.2).
fn opponent_a_pirate_of_yours_damaged(q: &dyn Query, malcolm: ObjectId, you: PlayerId, dealt: &DamageDealt) -> Option<PlayerId> {
    match dealt.target {
        Target::Player(p)
            if dealt.amount > 0
                && p != you
                && dealt.controller == you
                && q.obj(dealt.source).zone.is(ZoneKind::Battlefield)
                && dealt.chars(q).has_subtype(q.words(malcolm).subtype(Subtype::Pirate)) =>
        {
            Some(p)
        }
        _ => None,
    }
}

/// "Whenever one or more Pirates you control deal damage to your opponents" (CR 603.2c). The game records each Pirate's damage to each
/// player as an event of its own; `sums_per_subject` makes one trigger of all dealt at once, counting them in `data[0]`, with `data[1]`
/// the place in the history where they begin (the events are recorded after the triggers are found).
fn pirates_you_control_deal_damage_to_opponents(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    opponent_a_pirate_of_yours_damaged(q, me.source, me.controller, &DamageDealt::of(event)?)?;
    Some(Fired { subject: Target::None, data: [1, q.history().head()] })
}

/// "You create a Treasure token for each opponent dealt damage" (CR 111.10a): each opponent once, however many of the Pirates hit that
/// player, and only the damage that triggered this, not what has been dealt since.
fn a_treasure_for_each_opponent_dealt_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let [hits, first] = item.data;
    let mut damaged: Vec<PlayerId> = Vec::new();
    let dealt = g.history().all().iter().skip(first as usize).filter_map(|r| DamageDealt::of(&r.event));
    for p in dealt.filter_map(|d| opponent_a_pirate_of_yours_damaged(g, item.object, item.controller, &d)).take(hits as usize) {
        if !damaged.contains(&p) {
            damaged.push(p);
        }
    }
    tokens::create_by_rule(g, item.controller, &TREASURE, damaged.len() as u32, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, pirates_you_control_deal_damage_to_opponents),
        a_treasure_for_each_opponent_dealt_damage,
        "Whenever one or more Pirates you control deal damage to your opponents, you create a Treasure token for each opponent dealt damage. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
    )
    .sums_per_subject()],
    ..oracle::MALCOLM_KEEN_EYED_NAVIGATOR
};

pub static EXTRA: &[&CardDef] = &[&TREASURE];
