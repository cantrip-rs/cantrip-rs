use cantrip_api::*;
use cantrip_mechanics::{copy, regenerate, targets, triggers};
use cantrip_oracle as oracle;

fn is_opponent(q: &dyn Query, you: PlayerId, player: PlayerId) -> bool {
    q.state().opponents(you).any(|o| o == player)
}

/// "[Another opponent's] nonland permanents": `t` is one, controlled by an opponent of `you` other than `first`, who controlled the
/// permanent the spell targeted as it was cast.
fn another_opponents_nonland_permanent(q: &dyn Query, you: PlayerId, first: PlayerId, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    targets::permanent(q, id) && !q.chars(id).is(CardType::Land) && q.controller(id) != first && is_opponent(q, you, q.controller(id))
}

/// "Whenever you cast an instant or sorcery spell that targets only a single nonland permanent an opponent controls, if another
/// opponent controls one or more nonland permanents that spell could target" (CR 603.4): judged by the spell's own words, as it is
/// cast and again as the ability resolves.
fn aimed_at_one_opponents_with_anothers_to_aim_at(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (spell, player, only) = triggers::spell_cast_targeting_only_one_permanent(q, event)?;
    let chars = q.chars(spell);
    let you = me.controller;
    let first = q.controller(only);
    let fires = player == you
        && (chars.is(CardType::Instant) || chars.is(CardType::Sorcery))
        && !q.chars(only).is(CardType::Land)
        && is_opponent(q, you, first)
        && copy::could_target_one(q, spell, |q, t| another_opponents_nonland_permanent(q, you, first, t));
    fires.then_some(Fired { subject: Target::Object(spell), data: [first.0.into(), 0] })
}

/// "Another" opponent is one other than whoever controlled the permanent the spell targeted as the ability triggered (`data[0]`), also
/// when the spell has been given a new target since.
fn copy_for_one_of_those(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let first = PlayerId(item.data[0] as u8);
    copy::copy_choosing_one_it_could_target(g, item, |q, t| another_opponents_nonland_permanent(q, item.controller, first, t))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, aimed_at_one_opponents_with_anothers_to_aim_at),
            copy_for_one_of_those,
            "Whenever you cast an instant or sorcery spell that targets only a single nonland permanent an opponent controls, if another opponent controls one or more nonland permanents that spell could target, choose one of those permanents. Copy that spell. The copy targets the chosen permanent.",
        ),
        ability(cost("{1}{B}"), regenerate::this_effect, "{1}{B}: Regenerate this creature."),
    ],
    ..oracle::EXTERMINATOR_MAGMARCH
};
