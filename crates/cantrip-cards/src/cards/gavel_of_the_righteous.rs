use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip_one_of};
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+1 for each counter on this Equipment." (CR 613.4c, 122.1): counters of every kind.
fn plus_one_for_each_counter(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let count = view.state().obj(source).counters_in_all() as i32;
    chars.power = chars.power.map(|p| p + count);
    chars.toughness = chars.toughness.map(|t| t + count);
}

/// "As long as this Equipment has four or more counters on it, equipped creature" (CR 122.1, 604.1).
fn equipped_creature_while_four_or_more_counters(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attached_object(view, source, affected, so_far) && view.state().obj(source).counters_in_all() >= 4
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            effects::charge_counters_on_self::<1>,
            "At the beginning of combat on your turn, put a charge counter on this Equipment.",
        ),
        equip_one_of(
            &[
                ExtraCost { text: "Pay {3}", cost: Cost::mana(mana("{3}")) },
                ExtraCost { text: "Remove a counter from this Equipment", cost: REMOVE_A_COUNTER },
            ],
            "Equip\u{2014}Pay {3} or remove a counter from this Equipment.",
        ),
    ],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_one_for_each_counter, "Equipped creature gets +1/+1 for each counter on this Equipment."),
        static_ability(Layer::Ability, equipped_creature_while_four_or_more_counters, statics::have_double_strike, "As long as this Equipment has four or more counters on it, equipped creature has double strike."),
    ],
    ..oracle::GAVEL_OF_THE_RIGHTEOUS
};
