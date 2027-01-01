use cantrip_api::*;
use cantrip_mechanics::{replacements, statics};
use cantrip_oracle as oracle;

const TEXT: &str = "Commander creatures you own have \"This creature enters with an additional +1/+1 counter on it\" and \"Other creatures you control enter with an additional +1/+1 counter on them.\"";

/// "Other creatures you control enter with an additional +1/+1 counter on them" (CR 614.1d, 614.12): a creature, as it would
/// exist on the battlefield, entering under the commander's controller, and never the commander that has the ability.
fn other_creatures_you_control(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.controller == asker.controller
            && z.object != asker.source
            && q.chars(z.object).is(CardType::Creature))
}

/// The two abilities, given as one effect in one layer (CR 613.1f).
fn has_both_abilities(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::has_delayed_ability::<0>(view, source, chars);
    statics::has_delayed_ability::<1>(view, source, chars);
}

/// Both quoted abilities are each commander creature's own (CR 613.1f), so its controller is "you" in them. The commander
/// has them as it would exist on the battlefield while it enters, so the first applies to it (CR 614.12); the second works
/// only once it is there, not for creatures entering with it (the ruling, 2022-06-10).
pub static CARD: CardDef = CardDef {
    delayed: &[
        AbilityDef::EntersWith(EntersWithDef {
            counter: |_, _| CounterKind::PlusOne,
            count: |_, _| 1,
            text: "This creature enters with an additional +1/+1 counter on it.",
        }),
        given_replacement(
            replacement(
                ReplacementKind::ZoneChange,
                other_creatures_you_control,
                replacements::enters_with_an_additional_plus_one_counter,
                "enters with an additional +1/+1 counter",
            ),
            "Other creatures you control enter with an additional +1/+1 counter on them.",
        ),
    ],
    statics: &[
        static_ability(Layer::Ability, statics::commander_creatures_you_own, has_both_abilities, TEXT),
    ],
    ..oracle::MASTER_CHEF
};
