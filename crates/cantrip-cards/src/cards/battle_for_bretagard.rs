use cantrip_api::*;
use cantrip_mechanics::{choose, select, tokens};
use cantrip_oracle as oracle;

fn copy_tokens_with_different_names(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut tokens = g.permanents_of(item.controller);
    tokens.retain(|&id| g.obj(id).token && (g.chars(id).is(CardType::Artifact) || g.chars(id).is(CardType::Creature)));
    let rule = select::Selection::of(select::ANY_NUMBER, &[select::DIFFERENT_NAMES]).called("artifact and/or creature token");
    let chosen = choose::select(g, item.controller, item.object, Purpose::CopyWhich, tokens, rule)?;
    let copies: Vec<(Copiable, PlayerId)> = chosen.iter().map(|&token| (g.copiable_values(token), item.controller)).collect();
    g.create_token_copies_together(&copies)?;
    Ok(())
}

/// Three chapters (CR 715.2). The third targets nothing: as it resolves its controller chooses any number of their artifact and creature
/// tokens, no two sharing a name (CR 201.2b), and gets a copy of each, all at once (CR 707.2).
pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, tokens::create_a_human_warrior, "I \u{2014} Create a 1/1 white Human Warrior creature token."),
        chapter(2, tokens::create_an_elf_warrior, "II \u{2014} Create a 1/1 green Elf Warrior creature token."),
        chapter(3, copy_tokens_with_different_names, "III \u{2014} Choose any number of artifact tokens and/or creature tokens you control with different names. For each of them, create a token that's a copy of it."),
    ],
    ..oracle::BATTLE_FOR_BRETAGARD
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_WARRIOR_1_1_WHITE, &tokens::ELF_WARRIOR];
