use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::{delayed, effects, fight, targets};
use cantrip_oracle as oracle;

/// "When this creature dies, draw two cards." (CR 121.1, 603.10a): the granted ability, the card's delayed ability 0; its controller
/// draws two.
fn draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)
}

/// Chapter III: "Until end of turn, target creature you control gains 'When this creature dies, draw two cards.' Then that creature
/// fights up to one other target creature." (CR 611.2a, 608.2c, 701.14): the grant comes first and the fight after it, the sentence
/// ending between them (CR 608.2c), so the creature fights with the ability already granted. Nothing is gained if the first target
/// is gone, and the fight needs both creatures still legal (CR 608.2b); Super Hero Civil War's fight is the same.
fn chapter_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::first_target_gains_its_delayed_ability_until_end_of_turn(g, item)?;
    g.end_sentence();
    fight::first_target_fights_second(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, |g, item| effects::scry(g, item, 2), "I \u{2014} Scry 2."),
        chapter(2, effects::plus_one_counters_on_target::<2>, "II \u{2014} Put two +1/+1 counters on target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        chapter(
            3,
            chapter_three,
            "III \u{2014} Until end of turn, target creature you control gains \"When this creature dies, draw two cards.\" Then that creature fights up to one other target creature.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN.optional()]),
    ],
    delayed: &[triggered(THIS_DIES, draw_two, "When this creature dies, draw two cards.")],
    ..oracle::FALL_OF_GIL_GALAD
};
