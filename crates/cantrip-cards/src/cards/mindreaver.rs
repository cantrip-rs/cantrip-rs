use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, exile the top three cards of target player's library." The
/// cards are exiled face up with this creature (CR 406.3, 607.2a), so its ability can name them. Fewer than three cards exile what is there.
fn exile_top_three_of_target_player_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.exile_with(&top_of_library(g, player, 3), g.linked(item), false);
    Ok(())
}

/// "Spell with the same name as a card exiled with this creature" (CR 115.1, 201.2a, 607.2a). Only this card prints it.
fn spell_with_the_name_of_a_card_exiled_with_this(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if statics::spell_named_as_a_card_exiled_with(q, asker, id))
}
const SPELL_WITH_THE_NAME_OF_A_CARD_EXILED_WITH_THIS: TargetSpec = target(spell_with_the_name_of_a_card_exiled_with_this);

/// "{U}{U}, Sacrifice this creature: Counter target spell with the same name as a card exiled with this creature." (CR 602.2, 118.3,
/// 701.21a): the sacrifice is a cost, and the target is a spell named as a card this creature exiled.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
            exile_top_three_of_target_player_with_this,
            "Heroic \u{2014} Whenever you cast a spell that targets this creature, exile the top three cards of target player's library.",
        )
        .targets(&[targets::PLAYER]),
        ability(
            cost("{U}{U}").and(SACRIFICE_THIS),
            effects::counter_first_target,
            "{U}{U}, Sacrifice this creature: Counter target spell with the same name as a card exiled with this creature.",
        )
        .targets(&[SPELL_WITH_THE_NAME_OF_A_CARD_EXILED_WITH_THIS]),
    ],
    ..oracle::MINDREAVER
};
