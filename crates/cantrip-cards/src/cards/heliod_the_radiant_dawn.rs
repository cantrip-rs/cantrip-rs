use cantrip_api::*;
use cantrip_mechanics::{effects, history, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Target enchantment card that isn't a God from your graveyard" (CR 115.1), God read through the words of this text (CR 612.2).
fn enchantment_card_not_a_god_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Enchantment])
        && matches!(t, Target::Object(id) if !q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::God)))
}

/// "Spells you cast cost {1} less to cast for each card your opponents have drawn this turn." (CR 601.2f, 121.1): all the cards of
/// all of them together, one who has left the game among them.
fn less_for_each_card_your_opponents_drew(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let you = q.controller(source);
    match costed {
        Costed::Spell(_) if player == you => CostDelta::less(q.state().opponents_ever(you).map(|p| history::drawn_this_turn(q, p)).sum::<usize>() as u32),
        _ => CostDelta::NONE,
    }
}

pub static BACK: CardDef = CardDef {
    flash_rules: &[statics::spells_you_cast],
    cost_changes: &[less_for_each_card_your_opponents_drew],
    ..oracle::HELIOD_THE_WARPED_ECLIPSE
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::return_first_target_to_hand,
            "When Heliod enters, return target enchantment card that isn't a God from your graveyard to your hand.",
        )
        .targets(&[target(enchantment_card_not_a_god_in_your_graveyard)]),
        ability(cost("{3}{U/P}"), effects::transform_self, "{3}{U/P}: Transform Heliod. Activate only as a sorcery.").sorcery_speed(),
    ],
    back: Some(&BACK),
    ..oracle::HELIOD_THE_RADIANT_DAWN
};
