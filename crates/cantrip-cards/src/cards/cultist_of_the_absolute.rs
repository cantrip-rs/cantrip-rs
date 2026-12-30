use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "... have flying, deathtouch, "Ward—Pay 3 life," and "At the beginning of your upkeep, sacrifice a creature."" (CR 613.1f):
/// one part of the effect, so what takes abilities away takes them together.
fn flying_deathtouch_ward_and_sacrifice(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_flying(q, source, chars);
    statics::have_deathtouch(q, source, chars);
    statics::has_delayed_ability::<0>(q, source, chars);
    statics::has_delayed_ability::<1>(q, source, chars);
}

/// The abilities are each commander's own, so "you" in them is the commander's controller. The effect's layer 6 part is written
/// first (CR 613.6).
pub static CARD: CardDef = CardDef {
    delayed: &[
        triggers::ward_life::<3>("Ward\u{2014}Pay 3 life."),
        triggered(triggers::YOUR_UPKEEP, effects::sacrifice_a_creature, "At the beginning of your upkeep, sacrifice a creature."),
    ],
    statics: &[
        static_ability(
            Layer::Ability,
            statics::commander_creatures_you_own,
            flying_deathtouch_ward_and_sacrifice,
            "Commander creatures you own have flying, deathtouch, \"Ward\u{2014}Pay 3 life,\" and \"At the beginning of your upkeep, sacrifice a creature.\"",
        ),
        static_ability(Layer::PtModify, statics::commander_creatures_you_own, statics::plus_pt::<3, 3>, "Commander creatures you own get +3/+3.")
            .continues(),
    ],
    ..oracle::CULTIST_OF_THE_ABSOLUTE
};
