use cantrip_api::*;
use cantrip_mechanics::{battle_cry, tokens, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets Rosnakht, create a 0/1 red Kobold creature token named Kobolds of Kher Keep."
/// (CR 603.2, 601.2c, 111.1).
fn create_kobolds(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::KOBOLDS_OF_KHER_KEEP, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        battle_cry::TRIGGER,
        triggered(
            triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
            create_kobolds,
            "Heroic \u{2014} Whenever you cast a spell that targets Rosnakht, create a 0/1 red Kobold creature token named Kobolds of Kher Keep.",
        ),
    ],
    ..oracle::ROSNAKHT_HEIR_OF_ROHGAHH
};

pub static EXTRA: &[&CardDef] = &[&tokens::KOBOLDS_OF_KHER_KEEP];
