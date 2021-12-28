from datetime import datetime, timedelta, timezone
import json
import os
import urllib.request
import urllib.parse
import boto3

BASE_URL = os.environ['BASE_URL']
ROOMS_URL = BASE_URL + '/rooms/'

room_id = '20603393'
#room_id = '39768401' # for test

ec2 = boto3.client('ec2')
ssm = boto3.client("ssm")

def get_api_key() -> str:
	response = ssm.get_parameter(
       Name="/prod/CHATWORK_API_KEY/CHAT_NOTIFICATION",
	   WithDecryption=True
   )
	return response["Parameter"]["Value"]

def post_message(room_id : str, message):
    url = ROOMS_URL + room_id + "/messages"
    headers = { 'X-ChatWorkToken': get_api_key() }
    data = urllib.parse.urlencode({'body': message})
    req = urllib.request.Request(url, data.encode('utf-8'), headers)
    with urllib.request.urlopen(req) as res:
        body = res.read()
    return body

def lambda_handler(event, context) -> str:
    instance_state_list = [
        'running',
#        'stopped'  # for test
    ]
    response = ec2.describe_instances(
                    Filters=[
                        {
                            'Name': 'instance-state-name',
                            'Values': instance_state_list
                        },
                        {
                            'Name': 'tag:Level',
                            'Values': [ 'Test' ]
                        }
                    ]
                )
    reservations = response['Reservations']
    message = None
    if len(reservations) > 0:
        message = '稼働中のテストサーバーがあります。確認の上、不要な場合は削除をお願いします。\n'
        JST = timezone(timedelta(hours=+9))
        states = []
        for reservation in reservations:
            for instance in reservation['Instances']:
                state = {}
                for tag in instance['Tags']:
                    if tag['Key'] == 'User':
                        state['user'] = tag['Value']
                    if tag['Key'] == 'Name':
                        state['server'] = tag['Value']
                state['launchTime'] = instance['LaunchTime'].astimezone(JST)
                states.append(state)
        message += '    サーバー名             ユーザー名  起動日時\n'
        format_str = '%a %b %d %H:%M:%S %Z %Y'
        for state in states:
            message += '    ' + state['server'] + '  ' + state['user'] + '    ' + state['launchTime'].strftime(format_str) + '\n'
    else:
#        message = "no runninng test server" # for test
        pass

    if message is not None:
        post_message(room_id, message)
    return "ok"
