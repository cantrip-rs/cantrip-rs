use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

const WARD: AbilityDef = triggers::ward::<1>("Ward {1} (Whenever this permanent becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)");

/// "Svyelun has indestructible as long as you control at least two other Merfolk." (CR 604.1, 613.1f): only herself, counting the other
/// permanents you control that are Merfolk as the earlier layers made them, the type read through her words (CR 612.2).
fn itself_while_you_control_two_other_merfolk(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let state = view.state();
    let you = state.obj(source).controller;
    let merfolk = view.words(source).subtype(Subtype::Merfolk);
    let other_merfolk = |&&id: &&ObjectId| id != source && state.obj(id).controller == you && view.chars(id).has_subtype(merfolk);
    affected == source && state.battlefield().iter().filter(other_merfolk).count() >= 2
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, |g, item| effects::draw(g, item, 1), "Whenever Svyelun attacks, draw a card.")],
    delayed: &[WARD],
    statics: &[
        static_ability(
            Layer::Ability,
            itself_while_you_control_two_other_merfolk,
            statics::have_indestructible,
            "Svyelun has indestructible as long as you control at least two other Merfolk.",
        ),
        static_ability(
            Layer::Ability,
            statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>,
            statics::grant_delayed_ability,
            "Other Merfolk you control have ward {1}.",
        ),
    ],
    ..oracle::SVYELUN_OF_SEA_AND_SKY
};
