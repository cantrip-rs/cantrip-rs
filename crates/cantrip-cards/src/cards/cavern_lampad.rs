use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// "Enchanted creature has intimidate" (CR 702.13, 613.1f, layer 6): the keyword is added to the enchanted creature only.
fn have_intimidate(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Intimidate);
}

/// Bestow {5}{B} (CR 702.103): as an Aura, the enchanted creature gets +2/+2 (CR 613.4c) and has intimidate.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::CAVERN_LAMPAD);

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2."),
        static_ability(Layer::Ability, attach::attached_object, have_intimidate, "Enchanted creature has intimidate."),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{5}{B}"),
    ..oracle::CAVERN_LAMPAD
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
