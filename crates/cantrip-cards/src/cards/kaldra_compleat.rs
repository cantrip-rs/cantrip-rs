use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_oracle as oracle;

fn keywords(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    for k in [Keyword::FirstStrike, Keyword::Trample, Keyword::Indestructible, Keyword::Haste] {
        chars.keywords = chars.keywords.with(k);
    }
}

/// Exile that creature: nothing if it has already left the battlefield (CR 400.7).
fn exile_damaged(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject
        && cantrip_mechanics::targets::permanent(g, creature)
    {
        g.exile(creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        LIVING_WEAPON,
        equip(mana("{7}"), "Equip {7}"),
    ],
    delayed: &[triggered(cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE, exile_damaged, "Whenever this creature deals combat damage to a creature, exile that creature.")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, cantrip_mechanics::statics::plus_pt::<5, 5>, "Equipped creature gets +5/+5."),
        static_ability(Layer::Ability, attached_object, keywords, "Equipped creature has first strike, trample, indestructible and haste."),
        static_ability(Layer::Ability, attached_object, cantrip_mechanics::statics::grant_delayed_ability, "Equipped creature has \"Whenever this creature deals combat damage to a creature, exile that creature.\""),
    ],
    ..oracle::KALDRA_COMPLEAT
};


pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
