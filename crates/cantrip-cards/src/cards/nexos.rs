use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Basic lands you control" (CR 205.4c, 613.1f): a land the source's controller controls that has the basic supertype, as the
/// earlier layers made it.
fn your_basic_lands(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_lands(q, source, affected, so_far) && so_far.supertypes.basic
}

/// "Strategic Coordinator \u{2014} Basic lands you control have "{T}: Add {C}{C}. Spend this mana only on costs that contain
/// {X}."" (CR 207.2c, 613.1f, 106.6): the land is the source of the ability, and `ManaRestriction::XCosts` judges every kind of
/// cost, X of 0 included (the rulings).
pub static CARD: CardDef = CardDef {
    delayed: &[mana_ability(TAP, add_n(Mana::C, 2).only_for(ManaRestriction::XCosts), "{T}: Add {C}{C}. Spend this mana only on costs that contain {X}.")],
    statics: &[static_ability(
        Layer::Ability,
        your_basic_lands,
        statics::grant_delayed_ability,
        "Strategic Coordinator \u{2014} Basic lands you control have \"{T}: Add {C}{C}. Spend this mana only on costs that contain {X}.\"",
    )],
    ..oracle::NEXOS
};
