<!--------------- /qompassai/rust/README.md -------------->
<!--------------------Qompass AI PHP -------------------->
<!-- Copyright (C) 2025 Qompass AI, All rights reserved -->
<!-- ----------------------------------------------------->

<h1 align="center">Qompass AI on PHP</h1>

<h2 align="center">Educational Content on the PHP Programming Language</h2>

![Repository Views](https://komarev.com/ghpvc/?username=qompassai-php)
![GitHub all releases](https://img.shields.io/github/downloads/qompassai/php/total?style=flat-square)

<p align="center">
  <a href="https://www.php.net/">
    <img src="https://img.shields.io/badge/PHP-777bb3?style=for-the-badge&logo=php&logoColor=white" alt="PHP">
  </a>
  <br>
  <a href="https://www.php.net/docs.php">
    <img src="https://img.shields.io/badge/PHP-Documentation-blue?style=flat-square" alt="PHP Documentation">
  </a>
  <a href="https://github.com/topics/php-tutorial">
    <img src="https://img.shields.io/badge/PHP-Tutorials-green?style=flat-square" alt="PHP Tutorials">
  </a>
  <br>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-Apache%202.0-blue.svg" alt="License: Apache 2.0"></a>
</p>


<details>
  <summary style="font-size: 1.4em; font-weight: bold; padding: 15px; background: #667eea; color: white; border-radius: 10px; cursor: pointer; margin: 10px 0;">
    <strong>
      <img src="https://raw.githubusercontent.com/qompassai/svg/main/assets/icons/php/php.svg" alt="Qompass AI PHP" style="height: 1em; vertical-align: -0.2em; margin-right: 0.25em;" />
      PHP Solutions
    </strong>
  </summary>
  <div style="background: #f8f9fa; padding: 15px; border-radius: 5px; margin-top: 10px; font-family: monospace;">

* [Qompass Ghost](https://github.com/qompassai/ghost)

  </div>

</details>

<details>
  <summary style="font-size: 1.4em; font-weight: bold; padding: 15px; background: #667eea; color: white; border-radius: 10px; cursor: pointer; margin: 10px 0;">
    <strong>▶️ Qompass AI Quick Start</strong>
  </summary>
  <div style="background: #f8f9fa; padding: 15px; border-radius: 5px; margin-top: 10px; font-family: monospace;">

```sh
curl -fSsL https://raw.githubusercontent.com/qompassai/php/main/scripts/quickstart.sh | sh
```
  </div>
  <blockquote style="font-size: 1.2em; line-height: 1.8; padding: 25px; background: #f8f9fa; border-left: 6px solid #667eea; border-radius: 8px; margin: 15px 0; box-shadow: 0 2px 8px rgba(0,0,0,0.1);">
    <details>
      <summary style="font-size: 1em; font-weight: bold; padding: 10px; background: #e9ecef; color: #333; border-radius: 5px; cursor: pointer; margin: 10px 0;">
        <strong>📄 We STRONGLY advise you read the script BEFORE running it 😉</strong>
      </summary>
      <pre style="background: #fff; padding: 15px; border-radius: 5px; border: 1px solid #ddd; overflow-x: auto;">
#!/bin/sh
# /qompassai/php/scripts/quickstart.sh
# Qompass AI PHP Quick Start
# Copyright (C) 2025 Qompass AI, All rights reserved
####################################################
set -eu
IFS='
'
XDG_BIN_HOME="${XDG_BIN_HOME:-$HOME/.local/bin}"
XDG_CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"
XDG_DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
mkdir -p "$XDG_BIN_HOME" "$XDG_CONFIG_HOME/php" "$XDG_DATA_HOME/php"
case ":$PATH:" in
*":$XDG_BIN_HOME:"*) ;;
*) PATH="$XDG_BIN_HOME:$PATH" ;;
esac
export PATH
NEEDED_TOOLS="git curl tar make gcc bash"
MISSING=""
for tool in $NEEDED_TOOLS; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    if [ -x "/usr/bin/$tool" ]; then
      ln -sf "/usr/bin/$tool" "$XDG_BIN_HOME/$tool"
      echo " → Added symlink for $tool"
    else
      MISSING="$MISSING $tool"
    fi
  fi
done
if [ -n "$MISSING" ]; then
  echo "⚠ Warning: Missing tools:$MISSING"
  echo "Please install these with your package manager."
  exit 1
fi
cat <<EOF >"/tmp/php_menu.$USER"
1 PHP 8.3.8   8.3.8
2 PHP 8.2.20  8.2.20
3 PHP 8.1.27  8.1.27
a All
q Quit
EOF
printf '╭────────────────────────────────────────────╮\n'
printf '│    Qompass AI · PHP Quick‑Start            │\n'
printf '╰────────────────────────────────────────────╯\n'
printf '    © 2025 Qompass AI. All rights reserved   \n\n'
awk 'NF==3 {printf " %s) %s\n", $1, $2}' "/tmp/php_menu.$USER"
printf ' a) all\n'
printf ' q) quit\n\n'
printf "Choose PHP versions to install [1]: "
read -r choice
[ -z "$choice" ] && choice="a"
[ "$choice" = "q" ] && exit 0
VERSIONS=""
if [ "$choice" = "a" ]; then
  VERSIONS=$(awk 'NF==3{print $3}' "/tmp/php_menu.$USER")
else
  for sel in $choice; do
    SELVER=$(awk -v k="$sel" '$1==k{print $3}' "/tmp/php_menu.$USER")
    if [ -z "$SELVER" ]; then
      echo "Unknown option: $sel"
      rm -f "/tmp/php_menu.$USER"
      exit 1
    fi
    VERSIONS="$VERSIONS $SELVER"
  done
fi
PHPENV_ROOT="$XDG_DATA_HOME/phpenv"
if ! [ -d "$PHPENV_ROOT" ]; then
  echo "==> Installing phpenv in $PHPENV_ROOT"
  git clone --depth=1 https://github.com/phpenv/phpenv.git "$PHPENV_ROOT"
  "$PHPENV_ROOT"/bin/phpenv install --skip-existing # just in case hook needed
fi
export PHPENV_ROOT
export PATH="$PHPENV_ROOT/bin:$PATH"
add_path_to_shell_rc() {
  rcfile=$1
  line="export PATH=\"$XDG_BIN_HOME:\$PATH\""
  if [ -f "$rcfile" ]; then
    if ! grep -Fxq "$line" "$rcfile"; then
      printf '\n# Added by Qompass AI PHP quickstart script\n%s\n' "$line" >>"$rcfile"
      echo " → Added PATH export to $rcfile"
    fi
  fi
}
add_phpenv_to_shell_rc() {
  rcfile=$1
  line="export PHPENV_ROOT=\"$PHPENV_ROOT\"; export PATH=\"\$PHPENV_ROOT/bin:\$PATH\""
  if [ -f "$rcfile" ]; then
    if ! grep -Fq "PHPENV_ROOT" "$rcfile"; then
      printf '\n# Added by Qompass AI PHP quickstart script\n%s\n' "$line" >>"$rcfile"
      echo " → Added PHPENV_ROOT to $rcfile"
    fi
  fi
}
add_path_to_shell_rc "$HOME/.bashrc"
add_path_to_shell_rc "$HOME/.zshrc"
add_path_to_shell_rc "$HOME/.profile"
add_phpenv_to_shell_rc "$HOME/.bashrc"
add_phpenv_to_shell_rc "$HOME/.zshrc"
add_phpenv_to_shell_rc "$HOME/.profile"
echo "==> Installing selected PHP version(s) (may take a while)..."
for VER in $VERSIONS; do
  echo " ▪ Installing PHP $VER"
  phpenv install --skip-existing "$VER"
done
LAST_VER=$(echo "$VERSIONS" | awk '{print $NF}')
phpenv global "$LAST_VER"
COMPOSER_BIN="$XDG_BIN_HOME/composer"
if ! [ -x "$COMPOSER_BIN" ]; then
  echo "==> Installing Composer (PHP package manager)..."
  curl -fsSL https://getcomposer.org/installer | php -- --install-dir="$XDG_BIN_HOME" --filename=composer
  chmod +x "$COMPOSER_BIN"
fi
echo "==> Installing common PHP developer tools (user-space)..."
PHP_TOOLS="phpunit php-cs-fixer phpcs phpcbf"
for tool in $PHP_TOOLS; do
  echo " ▪ composer global require $tool ..."
  composer global require "$tool" --no-interaction 2>/dev/null || true
done
echo "✅ Qmopass AI PHP Quicstart is complete!"
echo "→ Please restart your terminal or run 'export PATH=\"$XDG_BIN_HOME:\$PATH\"' to update your PATH."
rm -f "/tmp/php_menu.$USER"
exit 0</pre> </details> <p>Or, <a href="https://github.com/qompassai/php/blob/main/scripts/quickstart.sh" target="_blank">View the quickstart script</a>.</p>

  </blockquote>
</details>

</blockquote>
</details>

<details>
<summary style="font-size: 1.4em; font-weight: bold; padding: 15px; background: #667eea; color: white; border-radius: 10px; cursor: pointer; margin: 10px 0;"><strong>🧭 About Qompass AI</strong></summary>
<blockquote style="font-size: 1.2em; line-height: 1.8; padding: 25px; background: #f8f9fa; border-left: 6px solid #667eea; border-radius: 8px; margin: 15px 0; box-shadow: 0 2px 8px rgba(0,0,0,0.1);">

<div align="center">
  <p>Owner<br>
  Former Intelligence Officer<br>
  Educator & Learner<br>
  DeepTech Founder & CEO</p>
</div>

<h3>Publications</h3>
  <p>
    <a href="https://orcid.org/0000-0002-0302-4812">
      <img src="https://img.shields.io/badge/ORCID-0000--0002--0302--4812-green?style=flat-square&logo=orcid" alt="ORCID">
    </a>
    <a href="https://www.researchgate.net/profile/Matt-Porter-7">
      <img src="https://img.shields.io/badge/ResearchGate-Open--Research-blue?style=flat-square&logo=researchgate" alt="ResearchGate">
    </a>
    <a href="https://zenodo.org/communities/qompassai">
      <img src="https://img.shields.io/badge/Zenodo-Publications-blue?style=flat-square&logo=zenodo" alt="Zenodo">
    </a>
  </p>

<h3>Developer Programs</h3>

[![NVIDIA Developer](https://img.shields.io/badge/NVIDIA-Developer_Program-76B900?style=for-the-badge\&logo=nvidia\&logoColor=white)](https://developer.nvidia.com/)
[![Meta Developer](https://img.shields.io/badge/Meta-Developer_Program-0668E1?style=for-the-badge\&logo=meta\&logoColor=white)](https://developers.facebook.com/)
[![HackerOne](https://img.shields.io/badge/-HackerOne-%23494649?style=for-the-badge\&logo=hackerone\&logoColor=white)](https://hackerone.com/phaedrusflow)
[![HuggingFace](https://img.shields.io/badge/HuggingFace-qompass-yellow?style=flat-square\&logo=huggingface)](https://huggingface.co/qompass)
[![Epic Games Developer](https://img.shields.io/badge/Epic_Games-Developer_Program-313131?style=for-the-badge\&logo=epic-games\&logoColor=white)](https://dev.epicgames.com/)

<h3>Professional Profiles</h3>
  <p>
    <a href="https://www.linkedin.com/in/matt-a-porter-103535224/">
      <img src="https://img.shields.io/badge/LinkedIn-Owner-blue?style=flat-square&logo=linkedin" alt="Personal LinkedIn">
    </a>
    <a href="https://www.linkedin.com/company/95058568/">
      <img src="https://img.shields.io/badge/LinkedIn-Qompass--AI-blue?style=flat-square&logo=linkedin" alt="Startup LinkedIn">
    </a>
  </p>

<h3>Social Media</h3>
  <p>
    <a href="https://twitter.com/PhaedrusFlow">
      <img src="https://img.shields.io/badge/Twitter-@PhaedrusFlow-blue?style=flat-square&logo=twitter" alt="X/Twitter">
    </a>
    <a href="https://www.instagram.com/phaedrusflow">
      <img src="https://img.shields.io/badge/Instagram-phaedrusflow-purple?style=flat-square&logo=instagram" alt="Instagram">
    </a>
    <a href="https://www.youtube.com/@qompassai">
      <img src="https://img.shields.io/badge/YouTube-QompassAI-red?style=flat-square&logo=youtube" alt="Qompass AI YouTube">
    </a>
  </p>

</blockquote>
</details>

<details>
<summary style="font-size: 1.4em; font-weight: bold; padding: 15px; background: #ff6b6b; color: white; border-radius: 10px; cursor: pointer; margin: 10px 0;"><strong>🔥 How Do I Support</strong></summary>
<blockquote style="font-size: 1.2em; line-height: 1.8; padding: 25px; background: #fff5f5; border-left: 6px solid #ff6b6b; border-radius: 8px; margin: 15px 0; box-shadow: 0 2px 8px rgba(0,0,0,0.1);">

<div align="center">

<table>
<tr>
<th align="center">🏛️ Qompass AI Pre-Seed Funding 2023-2025</th>
<th align="center">🏆 Amount</th>
<th align="center">📅 Date</th>
</tr>
<tr>
<td><a href="https://github.com/qompassai/r4r" title="RJOS/Zimmer Biomet Research Grant Repository">RJOS/Zimmer Biomet Research Grant</a></td>
<td align="center">$30,000</td>
<td align="center">March 2024</td>
</tr>
<tr>
<td><a href="https://github.com/qompassai/PathFinders" title="GitHub Repository">Pathfinders Intern Program</a><br>
<small><a href="https://www.linkedin.com/posts/evergreenbio_bioscience-internships-workforcedevelopment-activity-7253166461416812544-uWUM/" target="_blank">View on LinkedIn</a></small></td>
<td align="center">$2,000</td>
<td align="center">October 2024</td>
</tr>
</table>

<br>
<h4>🤝 How To Support Our Mission</h4>

[![GitHub Sponsors](https://img.shields.io/badge/GitHub-Sponsor-EA4AAA?style=for-the-badge\&logo=github-sponsors\&logoColor=white)](https://github.com/sponsors/phaedrusflow)
[![Patreon](https://img.shields.io/badge/Patreon-Support-F96854?style=for-the-badge\&logo=patreon\&logoColor=white)](https://patreon.com/qompassai)
[![Liberapay](https://img.shields.io/badge/Liberapay-Donate-F6C915?style=for-the-badge\&logo=liberapay\&logoColor=black)](https://liberapay.com/qompassai)
[![Open Collective](https://img.shields.io/badge/Open%20Collective-Support-7FADF2?style=for-the-badge\&logo=opencollective\&logoColor=white)](https://opencollective.com/qompassai)
[![Buy Me A Coffee](https://img.shields.io/badge/Buy%20Me%20A%20Coffee-Support-FFDD00?style=for-the-badge\&logo=buy-me-a-coffee\&logoColor=black)](https://www.buymeacoffee.com/phaedrusflow)

<details markdown="1">
<summary><strong>🔐 Cryptocurrency Donations</strong></summary>

**Monero (XMR):**

<div align="center">
  <img src="https://raw.githubusercontent.com/qompassai/svg/main/assets/monero-qr.svg" alt="Monero QR Code" width="180">
</div>

<div style="margin: 10px 0;">
    <code>42HGspSFJQ4MjM5ZusAiKZj9JZWhfNgVraKb1eGCsHoC6QJqpo2ERCBZDhhKfByVjECernQ6KeZwFcnq8hVwTTnD8v4PzyH</code>
  </div>

<button onclick="navigator.clipboard.writeText('42HGspSFJQ4MjM5ZusAiKZj9JZWhfNgVraKb1eGCsHoC6QJqpo2ERCBZDhhKfByVjECernQ6KeZwFcnq8hVwTTnD8v4PzyH')" style="padding: 6px 12px; background: #FF6600; color: white; border: none; border-radius: 4px; cursor: pointer;">
    📋 Copy Address
  </button>
<p><i>Funding helps us continue our research at the intersection of AI, healthcare, and education</i></p>

</blockquote>
</details>
</details>

<details id="FAQ">
  <summary><strong>Frequently Asked Questions</strong></summary>

### Q: How do you mitigate against bias?

**TLDR - we do math to make AI ethically useful**

### A: We delineate between mathematical bias (MB) - a fundamental parameter in neural network equations - and algorithmic/social bias (ASB). While MB is optimized during model training through backpropagation, ASB requires careful consideration of data sources, model architecture, and deployment strategies. We implement attention mechanisms for improved input processing and use legal open-source data and secure web-search APIs to help mitigate ASB.

[AAMC AI Guidelines | One way to align AI against ASB](https://www.aamc.org/about-us/mission-areas/medical-education/principles-ai-use)

### AI Math at a glance

## Forward Propagation Algorithm

$$
y = w\_1x\_1 + w\_2x\_2 + ... + w\_nx\_n + b
$$

Where:

* $y$ represents the model output
* $(x\_1, x\_2, ..., x\_n)$ are input features
* $(w\_1, w\_2, ..., w\_n)$ are feature weights
* $b$ is the bias term

### Neural Network Activation

For neural networks, the bias term is incorporated before activation:

$$
z = \sum\_{i=1}^{n} w\_ix\_i + b
$$
$$
a = \sigma(z)
$$

Where:

* $z$ is the weighted sum plus bias
* $a$ is the activation output
* $\sigma$ is the activation function

### Attention Mechanism- aka what makes the Transformer (The "T" in ChatGPT) powerful

* [Attention High level overview video](https://www.youtube.com/watch?v=fjJOgb-E41w)

* [Attention Is All You Need Arxiv Paper](https://arxiv.org/abs/1706.03762)

The Attention mechanism equation is:

$$
\text{Attention}(Q, K, V) = \text{softmax}\left( \frac{QK^T}{\sqrt{d\_k}} \right) V
$$

Where:

* $Q$ represents the Query matrix
* $K$ represents the Key matrix
* $V$ represents the Value matrix
* $d\_k$ is the dimension of the key vectors
* $\text{softmax}(\cdot)$ normalizes scores to sum to 1

### Q: Do I have to buy a Linux computer to use this? I don't have time for that!

### A: No. You can run Linux and/or the tools we share alongside your existing operating system:

* Windows users can use Windows Subsystem for Linux [WSL](https://learn.microsoft.com/en-us/windows/wsl/install)
* Mac users can use [Homebrew](https://brew.sh/)
* The code-base instructions were developed with both beginners and advanced users in mind.

### Q: Do you have to get a masters in AI?

### A: Not if you don't want to. To get competent enough to get past ChatGPT dependence at least, you just need a computer and a beginning's mindset. Huggingface is a good place to start.

* [Huggingface](https://docs.google.com/presentation/d/1IkzESdOwdmwvPxIELYJi8--K3EZ98_cL6c5ZcLKSyVg/edit#slide=id.p)

### Q: What makes a "small" AI model?

### A: AI models ~=10 billion(10B) parameters and below. For comparison, OpenAI's GPT4o contains approximately 200B parameters.

</details>


## License

This project is licensed under the [Apache License, Version 2.0](./LICENSE).

Copyright 2025 Qompass AI.

## Project template

The project template lives in [`template/`](template/). Start from it with `git clone --depth 1 --filter=blob:none --sparse https://github.com/qompassai/php.git <project>` followed by `git -C <project> sparse-checkout set template`, then move the contents of `template/` into the project root.
