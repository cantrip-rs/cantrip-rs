use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create X 0/1 red Kobold creature tokens named Kobolds of Kher Keep, where X is the amount of mana spent to cast it" (CR 601.2h,
/// 111.4): all the mana spent on its total cost, the commander tax included (CR 903.8), read from the spell, which answers still
/// once it has left the stack (CR 608.2h).
fn a_kobold_for_each_mana_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spent = g.obj(item.object).spent.total() as u32;
    tokens::create(g, item.controller, &tokens::KOBOLDS_OF_KHER_KEEP, spent)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CAST_THIS_SPELL,
            a_kobold_for_each_mana_spent,
            "When you cast this spell, create X 0/1 red Kobold creature tokens named Kobolds of Kher Keep, where X is the amount of mana spent to cast it.",
        ),
        ability(sacrifice(1, targets::filters::another_creature), effects::this_gets::<1, 0>, "Sacrifice another creature: Prossh gets +1/+0 until end of turn."),
    ],
    ..oracle::PROSSH_SKYRAIDER_OF_KHER
};

pub static EXTRA: &[&CardDef] = &[&tokens::KOBOLDS_OF_KHER_KEEP];
