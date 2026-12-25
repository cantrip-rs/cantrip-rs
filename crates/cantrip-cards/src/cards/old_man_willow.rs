use cantrip_api::*;
use cantrip_mechanics::{effects, lands, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Another creature or a token": a creature other than the permanent whose ability asks (`Choice::source`), or any token - that
/// permanent included, where it is a token copy.
fn another_creature_or_token(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| q.obj(id).token || (id != choice.source && q.chars(id).is(CardType::Creature)))
}

const UP_TO_ONE_OTHER_CREATURE_OR_TOKEN: Selection =
    Selection::of(select::up_to(1), &[select::part(&(another_creature_or_token as SelectFn), 0, "")]).called("other creature or token");

/// "You may sacrifice another creature or a token. When you do" (CR 701.21a, 603.12): the choice is made as the triggered ability
/// resolves; the reflexive trigger is created only if a permanent was actually sacrificed.
fn sacrifice_for_minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_sacrifice_when_you_do(g, item, UP_TO_ONE_OTHER_CREATURE_OR_TOKEN)
}

pub static CARD: CardDef = CardDef {
    // "Old Man Willow's power and toughness are each equal to the number of lands you control" (CR 604.3, layer 7a): a
    // characteristic-defining ability, so it works in every zone, counting its owner's lands off the battlefield.
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_lands_you_control,
        "Old Man Willow's power and toughness are each equal to the number of lands you control.",
    )
    .lost_pt(0, 0)],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        sacrifice_for_minus_two,
        "Whenever Old Man Willow attacks, you may sacrifice another creature or a token. When you do, target creature an opponent controls gets -2/-2 until end of turn.",
    )],
    delayed: &[delayed_trigger(effects::target_creature_gets::<-2, -2>, "When you do, target creature an opponent controls gets -2/-2 until end of turn.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::OLD_MAN_WILLOW
};
