use cantrip_api::*;
use cantrip_mechanics::statics::{base_pt, have_flying_and_first_strike, have_trample_and_haste};
use cantrip_mechanics::{attach::attached_object, effects, targets, triggers};
use cantrip_oracle as oracle;

// "Enchanted creature has base power and toughness 9/9 and has flying, first strike, trample, and haste.": one effect in
// layers 6 and 7b (CR 613.6).

fn have_the_four_keywords(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_flying_and_first_strike(q, source, chars);
    have_trample_and_haste(q, source, chars);
}

/// "It deals that much damage to each other opponent" (CR 120.3, 608.2h): the creature is the source, not this Aura.
fn it_deals_that_much(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::deals_that_much_damage_to_each_other_opponent(g, item, ObjectId(item.data[1]))
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::attached_creature_deals_combat_damage_to_an_opponent),
        it_deals_that_much,
        "Whenever enchanted creature deals combat damage to an opponent, it deals that much damage to each other opponent.",
    )
    .damage_amount()],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_the_four_keywords, "Enchanted creature has flying, first strike, trample, and haste."),
        static_ability(Layer::PtSet, attached_object, base_pt::<9, 9>, "Enchanted creature has base power and toughness 9/9.").continues(),
    ],
    ..oracle::SUPER_STATE
};
