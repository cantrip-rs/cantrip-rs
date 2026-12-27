use cantrip_api::*;
use cantrip_mechanics::triggers::annihilator;
use cantrip_mechanics::{effects, lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

const STATIC_TEXT: &str = "As long as this artifact has eight or more +1/+1 counters on it, it's a 0/0 creature in addition to its other types and it has annihilator 2.";

/// The creature type (CR 205.1b, 613.1d), the granted annihilator 2 (the card's delayed ability 0, CR 613.1f) and the base power and
/// toughness 0/0 (CR 613.4b): one ability applied in layers 4, 6 and 7b, the later parts applying wherever the first did (CR 613.6),
/// so only the first counts the counters. The 0/0 is set in timestamp order with other effects that set it (CR 613.7), such as
/// Humility's 1/1, and the +1/+1 counters are applied after it (CR 613.4c).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{C}").and(TAP),
            tokens::create_an_eldrazi_spawn,
            "{1}{C}, {T}: Create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\"",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_dies::<{ lands::sub(Subtype::Eldrazi) }>),
            effects::plus_one_counter_on_this,
            "Whenever another Eldrazi you control dies, put a +1/+1 counter on this artifact.",
        ),
    ],
    delayed: &[annihilator::<2>("Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of their choice.)")],
    statics: &[
        static_ability(Layer::Type, statics::itself_with_plus_one_counters::<8>, statics::creature_too, STATIC_TEXT),
        static_ability(Layer::Ability, statics::itself, statics::grant_delayed_ability, STATIC_TEXT).continues(),
        static_ability(Layer::PtSet, statics::itself, statics::base_pt::<0, 0>, STATIC_TEXT).continues(),
    ],
    ..oracle::IDOL_OF_FALSE_GODS
};
