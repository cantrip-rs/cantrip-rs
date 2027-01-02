use cantrip_api::*;
use cantrip_mechanics::{lands, targets, triggers};
use cantrip_oracle as oracle;

fn noncreature_nonland_that_player_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_that_player(q, id) && {
        let c = q.chars(id);
        !c.is(CardType::Creature) && !c.is(CardType::Land)
    })
}

fn take_it_until_the_end_of_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let duration = Duration::EndOfNextTurnOf(item.controller);
    g.gain_control(item.object, permanent, item.controller, duration);
    g.end_sentence();
    g.add_effect(item.object, permanent, EffectKind::AddKeywords(Keywords::of(&[Keyword::CantBeSacrificed])), duration);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Villain) }>),
        take_it_until_the_end_of_your_next_turn,
        "Whenever one or more Villains you control deal combat damage to a player, gain control of target noncreature, nonland permanent that player controls until the end of your next turn. It gains \"This permanent can't be sacrificed\" until the end of your next turn.",
    )
    .sums_per_subject()
    .targets(&[target(noncreature_nonland_that_player_controls)])],
    ..oracle::STILT_MAN_TOWERING_TERROR
};
