use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature and prevent all damage that
/// would be dealt to it this turn." (CR 603.2, 601.2c, 122.1, 615.1). The prevention is granted to this creature for the turn.
fn counter_and_prevent_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    prevention::this_turn(g, item, Target::Object(item.object), 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        counter_and_prevent_damage,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature and prevent all damage that would be dealt to it this turn.",
    )],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to it this turn.")],
    ..oracle::FAVORED_HOPLITE
};
