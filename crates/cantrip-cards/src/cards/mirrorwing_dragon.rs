use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player casts an instant or sorcery spell that targets only this creature" (CR 603.2, 115.1): any player's, with
/// that player in `data[0]`.
fn instant_or_sorcery_aimed_at_only_this(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (spell, player, only) = triggers::spell_cast_targeting_only_one_permanent(q, event)?;
    let chars = q.chars(spell);
    let kind = chars.is(CardType::Instant) || chars.is(CardType::Sorcery);
    (kind && only == me.source).then_some(Fired { subject: Target::Object(spell), data: [u32::from(player.0), 0] })
}

/// "That player copies that spell for each other creature they control that the spell could target. Each copy targets a different
/// one of those creatures." (CR 707.10d): the player who cast it controls the copies and says which order they go on the stack
/// (the ruling, 2016-07-13), other than Mirrorwing Dragon (CR 201.5).
fn that_player_copies_for_each_other_creature_they_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = PlayerId(item.data[0] as u8);
    copy::copy_for_each_it_could_target_for(g, item, player, item.subject, |q, t| {
        matches!(t, Target::Object(id) if id != item.object && targets::permanent(q, id) && q.chars(id).is(CardType::Creature) && q.controller(id) == player)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, instant_or_sorcery_aimed_at_only_this),
        that_player_copies_for_each_other_creature_they_control,
        "Whenever a player casts an instant or sorcery spell that targets only this creature, that player copies that spell for each other creature they control that the spell could target. Each copy targets a different one of those creatures.",
    )],
    ..oracle::MIRRORWING_DRAGON
};
