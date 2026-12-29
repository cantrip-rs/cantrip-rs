use cantrip_api::*;
use cantrip_mechanics::{devotion, statics::grant_delayed_ability};
use cantrip_oracle as oracle;

/// "Callaphe's power is equal to your devotion to blue" (CR 604.3, 700.5, layer 7a): a characteristic-defining ability counting the {U}
/// in the mana costs of permanents its controller controls, the color word read through the words of Callaphe's text (CR 612).
fn power_is_devotion_to_blue(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let blue = ColorSet::of(q.words(source).color(Color::Blue));
    chars.power = Some(devotion::devotion_in_layers(q, q.controller(source), blue) as i32);
}

const COSTS_MORE_TO_TARGET: &str = "Spells your opponents cast that target this permanent cost {1} more to cast.";

fn creatures_and_enchantments_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.controller(affected) == q.controller(source) && (so_far.is(CardType::Creature) || so_far.is(CardType::Enchantment))
}

/// "Spells your opponents cast that target this permanent cost {1} more to cast" (CR 601.2f), asked of all the permanents that
/// Callaphe gave it at once: {1} for each of them the spell targets, one targeted twice once. A permanent that has lost its
/// abilities has lost this one (CR 613.1f).
fn costs_more_for_each_target_with_the_ability(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let you = q.controller(source);
    if !matches!(costed, Costed::Spell(_)) || !q.state().opponents(you).any(|p| p == player) {
        return CostDelta::NONE;
    }
    let has_it = |id: ObjectId| q.chars(id).abilities.iter().flatten().any(|&ability| std::ptr::eq(q.card_table().ability(ability), &CARD.delayed[0]));
    let mut taxed: Vec<ObjectId> = targets.iter().filter_map(|t| t.object()).filter(|&id| q.is_on_battlefield(id) && q.controller(id) == you && has_it(id)).collect();
    taxed.sort_unstable();
    taxed.dedup();
    CostDelta::more(taxed.len() as u32)
}

pub static CARD: CardDef = CardDef {
    // The ability given is only a mark on its permanent: what it does to costs is `cost_changes`.
    delayed: &[AbilityDef::Static(StaticDef { text: COSTS_MORE_TO_TARGET, layer: Layer::End, own: true, ..StaticDef::BLANK })],
    statics: &[
        characteristic_defining(Layer::PtDefine, power_is_devotion_to_blue, "Callaphe's power is equal to your devotion to blue.").lost_pt(0, 3),
        static_ability(
            Layer::Ability,
            creatures_and_enchantments_you_control,
            grant_delayed_ability,
            "Creatures and enchantments you control have \"Spells your opponents cast that target this permanent cost {1} more to cast.\"",
        ),
    ],
    cost_changes: &[costs_more_for_each_target_with_the_ability],
    ..oracle::CALLAPHE_BELOVED_OF_THE_SEA
};
