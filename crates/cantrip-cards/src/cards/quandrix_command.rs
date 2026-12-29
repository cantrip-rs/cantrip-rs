use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Target artifact or enchantment spell" (CR 115.1a): a spell on the stack with either card type.
fn artifact_or_enchantment_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Artifact) || q.chars(id).is(CardType::Enchantment))
}

/// "Choose two —" (CR 700.2, 700.2d): exactly two different modes, carried out in the order printed (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::return_first_target_to_hand, "Return target creature or planeswalker to its owner's hand.").targets(&[targets::CREATURE_OR_PLANESWALKER]),
    mode(effects::counter_first_target, "Counter target artifact or enchantment spell.").targets(&[target(artifact_or_enchantment_spell)]),
    mode(effects::two_plus_one_counters_on_target, "Put two +1/+1 counters on target creature.").targets(&[targets::CREATURE]),
    mode(library::target_player_shuffles_chosen_graveyard_cards, "Target player shuffles up to three target cards from their graveyard into their library.")
        .targets(&[targets::PLAYER, target(targets::card_in_their_graveyard).between(0, 3)]),
])
.choose(2, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::QUANDRIX_COMMAND };
