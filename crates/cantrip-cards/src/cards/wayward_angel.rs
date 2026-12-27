use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{self, is_black, itself_with_threshold, plus_pt};
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_oracle as oracle;

const THRESHOLD: &str = "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature gets +3/+3, is black, has trample, and has \"At the beginning of your upkeep, sacrifice a creature.\"";

/// "Has trample, and has [an ability]" (CR 702.19, 613.1f): one part of the effect, in layer 6.
fn has_trample_and_the_upkeep_ability(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_trample(view, source, chars);
    statics::grant_delayed_ability(view, source, chars);
}

/// Threshold (CR 207.2c) is one effect in three layers: the color, black alone (CR 105.3, 613.1e), then trample and the granted
/// ability (CR 613.1f), then +3/+3 (CR 613.4c), each continuing the one before it (CR 613.6).
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(YOUR_UPKEEP, effects::sacrifice_a_creature, "At the beginning of your upkeep, sacrifice a creature.")],
    statics: &[
        static_ability(Layer::Color, itself_with_threshold, is_black, THRESHOLD),
        static_ability(Layer::Ability, itself_with_threshold, has_trample_and_the_upkeep_ability, THRESHOLD).continues(),
        static_ability(Layer::PtModify, itself_with_threshold, plus_pt::<3, 3>, THRESHOLD).continues(),
    ],
    ..oracle::WAYWARD_ANGEL
};
