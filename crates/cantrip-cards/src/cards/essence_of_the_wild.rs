use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creatures you control enter as a copy of this creature" (CR 614.1c, 616.1c, 707.2): not a choice, for tokens and face-down creatures
/// too. A creature entering is one that would be a creature on the battlefield under your control (CR 614.12). It enters as a copy of this
/// creature as it is then, a copy of something else included, so its own "enters" abilities are not there to apply (the rulings).
fn creature_you_control(q: &dyn Query, me: &Asker, entering: &Entering) -> Option<ObjectId> {
    (entering.controller == me.controller && q.chars(entering.object).is(CardType::Creature)).then_some(me.source)
}

pub static CARD: CardDef = CardDef { enter_as_copy_rules: &[creature_you_control], ..oracle::ESSENCE_OF_THE_WILD };
