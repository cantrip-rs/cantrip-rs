use cantrip_api::*;
use cantrip_mechanics::{regenerate, statics};
use cantrip_oracle as oracle;

/// One static ability, applied in each layer it touches (CR 613.1f, 613.4c, 613.6). The ability it gives is in `delayed` (CR 701.19).
const HELLBENT: &str = "Hellbent \u{2014} As long as you have no cards in hand, this creature gets +1/+0 and has \"{B}: Regenerate this creature.\"";

pub static CARD: CardDef = CardDef {
    delayed: &[ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature.")],
    statics: &[
        static_ability(Layer::Ability, statics::itself_while_no_cards_in_hand, statics::grant_delayed_ability, HELLBENT),
        static_ability(Layer::PtModify, statics::itself_while_no_cards_in_hand, statics::plus_pt::<1, 0>, HELLBENT).continues(),
    ],
    ..oracle::GOBHOBBLER_RATS
};
