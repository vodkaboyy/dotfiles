#!/usr/bin/env python3
"""saludo.py [n]: un paisaje ASCII pequeño, distinto cada vez, debajo de los datos de la terminal."""
import json,os,random,sys
try: A=json.load(open(os.path.expanduser('~/.cache/ascii-desk/theme.json')))['acc']
except (OSError,ValueError,KeyError): A=[193,164,240]
R='\x1b[0m'; c=lambda r,g,b:f'\x1b[38;2;{r};{g};{b}m'; ac=c(*A); W=72
P=[r"""
                                              _..._
              /\                            .' .::::.
     /\      /  \        /\                :  ::::::::
    /  \/\  /    \  /\  /  \    /\         :  ::::::::
   /    \ \/      \/  \/    \  /  \/\      '. '::::::'
__/______\_________\___\_____\/____\_\_______'-.::''____""",r"""
        |\__/,|   (`\
      _.|o o  |_   ) )              ( ( (
     -(((---(((--------             ) ) )
   __________________________     .-------.
  |  todo en orden, vodkaboy |    | cafe  |]
  '--------------------------'    '-------'  """,r"""
           .        *            .       _
    *             ____      .         __|_|__      *
        .       .'    '.         *   /__o__o_\
   .           /  o  o  \    ~  ~  ~  \\_____//     .
         *    |   .--.   |      .        | |
    .          \_______ /            *   ' '     .  """,r"""
          _______________
   ______/  o   o   o   \_______       .  *     .
  |  []  []  []  []  []  []  [] \___        *
  |______________________________| _|=>  .        *
  =(oo)======(oo)=======(oo)===(oo)==============
  .'.'.'.'.'.'.'.'.'.'.'.'.'.'.'.'.'.'.'.'.'.'.'.""",r"""
                    |
          .     \   |   /      .            _  _
       .          .---.               __ __( \/ )__
   ~~~~~~~~~~--- /     \ ---~~~~~~~~~~~~~~~~\  /~~~~~~~
     ~~~~  ~~~~~~~~  ~~~~~~~  ~~~~~~   ~~~~~ \/ ~~~~~
   ~~~     ~~~~~    ~~~~~    ~~~~   ~~~~~      ~~~~ """,r"""
         .-""-.          .        +             .
        / .--. \     *       .         .-.
       / /    \ \                 .   (   )   *
       | |  * | |       .              '-'
   _.-'| |    | |'-._      ascii o nada
  '----'-'----'-'----'   . """]
n=int(sys.argv[1])%len(P) if sys.argv[1:] else random.randrange(len(P)); vivo='*o+O°@' 
for l in P[n].strip('\n').split('\n'):
    s=''
    for x,k in enumerate(l[:W]):
        if k in '/\\_|()[]{}\'"`-=<>,^': s+=c(165,165,174)+k
        elif k in '*o+~@': s+=ac+k
        elif k in '.:': s+=c(*[int(v*.62) for v in A])+k
        else: s+=(ac if k.isalpha() else c(120,120,130))+k
    print('   '+s+R)
print()
